// Relay Lumen: Benih Fajar untuk Replit / hosting Node.js apa pun. Tanpa dependensi.
// Cara pakai: buat repl Node.js, tempel file ini sebagai index.js, Run.
// URL publik repl (https://nama-repl.akun.repl.co) diisi ke LUMEN_RELAY_URL saat build.
//
// Relay hanya meneruskan pesan antar pemain di room yang sama. Dunia tetap berjalan
// di HP host (listen server).
const http = require("http");
const rooms = new Map();
const MAX_MSGS = 400;

function cors(res) {
  res.setHeader("Access-Control-Allow-Origin", "*");
  res.setHeader("Access-Control-Allow-Headers", "content-type");
  res.setHeader("Access-Control-Allow-Methods", "GET,POST,OPTIONS");
}

function roomOf(code) {
  if (!rooms.has(code)) rooms.set(code, { seq: 0, msgs: [], seen: Date.now() });
  const r = rooms.get(code);
  r.seen = Date.now();
  return r;
}

function readBody(req, cb) {
  let b = "";
  req.on("data", (c) => {
    b += c;
    if (b.length > 65536) req.destroy();
  });
  req.on("end", () => cb(b));
}

const server = http.createServer((req, res) => {
  cors(res);
  if (req.method === "OPTIONS") {
    res.writeHead(204);
    return res.end();
  }
  const url = new URL(req.url, "http://lumen.local");
  if (url.pathname === "/" || url.pathname === "/health") {
    res.writeHead(200, { "content-type": "text/plain" });
    return res.end("Lumen relay OK\n");
  }
  const m = url.pathname.match(/^\/room\/([A-Za-z0-9_-]{2,16})\/(send|recv)$/);
  if (!m) {
    res.writeHead(404);
    return res.end("not found");
  }
  const room = roomOf(m[1].toUpperCase());
  if (m[2] === "send" && req.method === "POST") {
    readBody(req, (b) => {
      try {
        const j = JSON.parse(b);
        const from = String(j.from || "?").slice(0, 32);
        const data = String(j.data || "").slice(0, 4000);
        if (data) {
          room.seq += 1;
          room.msgs.push({ seq: room.seq, from, data });
          while (room.msgs.length > MAX_MSGS) room.msgs.shift();
        }
        res.writeHead(200, { "content-type": "application/json" });
        res.end(JSON.stringify({ ok: true, seq: room.seq }));
      } catch (e) {
        res.writeHead(400, { "content-type": "application/json" });
        res.end("{}");
      }
    });
    return;
  }
  if (m[2] === "recv" && req.method === "GET") {
    const since = parseInt(url.searchParams.get("since") || "0", 10) || 0;
    const msgs = room.msgs.filter((x) => x.seq > since);
    res.writeHead(200, { "content-type": "application/json" });
    return res.end(JSON.stringify({ seq: room.seq, msgs }));
  }
  res.writeHead(405);
  res.end();
});

setInterval(() => {
  const now = Date.now();
  for (const [k, r] of rooms) if (now - r.seen > 30 * 60 * 1000) rooms.delete(k);
}, 60000);

const port = process.env.PORT || 3000;
server.listen(port, "0.0.0.0", () => console.log("Lumen relay di port " + port));
