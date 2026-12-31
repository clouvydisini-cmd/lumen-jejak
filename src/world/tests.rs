use super::*;

#[test]
fn zones_are_split_by_z() {
    assert_eq!(zone_at(-3.0), 0);
    assert_eq!(zone_at(-19.5), 1);
    assert_eq!(zone_at(-50.0), 2);
    assert_eq!(zone_at(-80.0), 3);
}

#[test]
fn garden_pillars_are_inside_the_garden() {
    for p in garden_pillars() {
        assert!(p.x.abs() < 14.0, "pilar x={}", p.x);
        assert!(p.y < -48.5 && p.y > -76.5, "pilar z={}", p.y);
    }
}

#[test]
fn closed_gate_blocks_and_open_gate_passes() {
    let mut prog = Progress::new();
    let solids = solids_for(&prog);
    // Coba berjalan menembus gerbang pertama dari (0, -18).
    let mut p = Vec2::new(0.0, -18.0);
    for _ in 0..40 {
        p = collide_move(p, Vec2::new(0.0, -0.1), &solids, PLAYER_RADIUS);
    }
    assert!(p.y > -19.0, "gerbang tertutup harus menahan pemain, y={}", p.y);

    prog.take_shard(0);
    let solids = solids_for(&prog);
    let mut p = Vec2::new(0.0, -18.0);
    for _ in 0..40 {
        p = collide_move(p, Vec2::new(0.0, -0.1), &solids, PLAYER_RADIUS);
    }
    assert!(p.y < -20.0, "gerbang terbuka harus bisa dilewati, y={}", p.y);
}

#[test]
fn walls_contain_the_player() {
    let solids = static_solids();
    let r = PLAYER_RADIUS;
    // Dorong ke kiri di plaza, tidak boleh menembus x = -9.
    let mut p = Vec2::new(-8.0, -8.0);
    for _ in 0..100 {
        p = collide_move(p, Vec2::new(-0.1, 0.0), &solids, r);
    }
    assert!(p.x >= -9.0 + r - 0.001, "x={}", p.x);
    // Dorong ke belakang (z positif), tidak boleh menembus z = 1.
    let mut p = Vec2::new(0.0, 0.2);
    for _ in 0..50 {
        p = collide_move(p, Vec2::new(0.0, 0.1), &solids, r);
    }
    assert!(p.y <= 1.0 - r + 0.001, "z={}", p.y);
}

#[test]
fn player_can_slide_along_a_wall() {
    let solids = static_solids();
    let start = Vec2::new(-8.6, -8.0);
    let p = collide_move(start, Vec2::new(-1.0, -0.5), &solids, PLAYER_RADIUS);
    assert!((p.x - start.x).abs() < 0.01, "x tidak boleh menembus dinding, x={}", p.x);
    assert!(p.y < start.y - 0.4, "harus tetap meluncur di sumbu z, z={}", p.y);
}

#[test]
fn progress_unlocks_gates_in_order() {
    let mut prog = Progress::new();
    assert!(!prog.open[0]);
    assert!(prog.take_shard(0));
    assert!(prog.open[0]);
    assert!(!prog.open[1]);
    assert!(prog.take_shard(1));
    assert!(prog.open[1]);
    assert!(!prog.open[2]);
    assert!(prog.take_shard(2));
    assert!(prog.open[2]);
    // Tidak bisa mengambil dua kali.
    assert!(!prog.take_shard(2));
    // Menara belum bisa dinyalakan sebelum 4 percikan.
    assert!(!prog.activate_beacon());
    assert!(prog.take_shard(3));
    assert_eq!(prog.count(), 4);
    assert!(prog.activate_beacon());
    assert!(prog.beacon_on);
    assert!(!prog.activate_beacon());
}

#[test]
fn focus_finds_shard_beacon_and_gate() {
    let mut prog = Progress::new();
    // Dekat percikan pertama.
    let s = shard_pos(0);
    assert_eq!(focus_at(Vec2::new(s.x - 0.5, s.z), &prog), Focus::Shard(0));
    // Jauh dari semua.
    assert_eq!(focus_at(Vec2::new(0.0, -3.0), &prog), Focus::None);
    // Di depan gerbang pertama yang masih tertutup (x 0, z -17.5).
    assert_eq!(focus_at(Vec2::new(0.0, -17.5), &prog), Focus::Gate(0));
    // Setelah diambil, fokus pindah.
    prog.take_shard(0);
    assert_eq!(focus_at(Vec2::new(s.x - 0.5, s.z), &prog), Focus::None);
    // Menara aktif hanya bila semua percikan terkumpul.
    assert_eq!(focus_at(Vec2::new(0.0, -86.0), &prog), Focus::None);
    for i in 1..4 {
        prog.take_shard(i);
    }
    assert_eq!(focus_at(Vec2::new(0.0, -86.0), &prog), Focus::Beacon);
}

#[test]
fn sight_line_is_blocked_by_walls_and_open_gates() {
    let mut prog = Progress::new();
    let solids = solids_for(&prog);
    // Dari plaza ke lorong: terhalang dinding gerbang.
    assert!(blocked(Vec2::new(-5.0, -15.0), Vec2::new(-5.0, -25.0), &solids));
    // Lewat pintu gerbang tertutup: tetap terhalang.
    assert!(blocked(Vec2::new(0.0, -15.0), Vec2::new(0.0, -25.0), &solids));
    // Setelah gerbang terbuka, garis lewat pintu tidak terhalang.
    prog.take_shard(0);
    let solids = solids_for(&prog);
    assert!(!blocked(Vec2::new(0.0, -15.0), Vec2::new(0.0, -25.0), &solids));
    // Dinding lorong tetap menghalangi.
    assert!(blocked(Vec2::new(0.0, -30.0), Vec2::new(8.0, -30.0), &solids));
}
