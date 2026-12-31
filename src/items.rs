//! Item, tas, resep kerajinan, dan statistik survival pemain.

pub const NI: usize = 10;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Item {
    Kayu = 0,
    Serat = 1,
    Batu = 2,
    Beri = 3,
    Kristal = 4,
    Daging = 5,
    DagingBakar = 6,
    Ramuan = 7,
    Obor = 8,
    Bilah = 9,
}

pub const ITEMS: [Item; NI] = [
    Item::Kayu,
    Item::Serat,
    Item::Batu,
    Item::Beri,
    Item::Kristal,
    Item::Daging,
    Item::DagingBakar,
    Item::Ramuan,
    Item::Obor,
    Item::Bilah,
];

impl Item {
    pub fn name(self) -> &'static str {
        match self {
            Item::Kayu => "KAYU",
            Item::Serat => "SERAT",
            Item::Batu => "BATU",
            Item::Beri => "BERI",
            Item::Kristal => "KRISTAL",
            Item::Daging => "DAGING",
            Item::DagingBakar => "DAGING BAKAR",
            Item::Ramuan => "RAMUAN",
            Item::Obor => "OBOR",
            Item::Bilah => "BILAH FAJAR",
        }
    }

    pub fn note(self) -> &'static str {
        match self {
            Item::Kayu => "Bahan bangunan dan kayu bakar.",
            Item::Serat => "Tali, sumbu, bahan ringan.",
            Item::Batu => "Untuk bilah dan api unggun.",
            Item::Beri => "Makanan kecil. +10 kenyang.",
            Item::Kristal => "Inti cahaya untuk ramuan dan bilah.",
            Item::Daging => "Mentah. Panggang dulu.",
            Item::DagingBakar => "Makanan hangat. +38 kenyang.",
            Item::Ramuan => "Memulihkan 45 nyawa.",
            Item::Obor => "Menerangi malam saat dibawa.",
            Item::Bilah => "Pedang fajar. Serangan lebih kuat.",
        }
    }

    /// Berapa nyawa yang dipulihkan bila dimakan. 0 = bukan makanan.
    pub fn heal(self) -> f32 {
        match self {
            Item::Ramuan => 45.0,
            Item::Beri => 4.0,
            _ => 0.0,
        }
    }

    /// Berapa kenyang yang dipulihkan bila dimakan.
    pub fn food(self) -> f32 {
        match self {
            Item::Beri => 10.0,
            Item::DagingBakar => 38.0,
            _ => 0.0,
        }
    }

    pub fn edible(self) -> bool {
        matches!(self, Item::Beri | Item::DagingBakar | Item::Ramuan)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Recipe {
    pub name: &'static str,
    pub note: &'static str,
    pub cost: [(Item, u32); 3],
    pub out: Option<Item>,
    pub fire: bool,
}

pub const RECIPES: [Recipe; 5] = [
    Recipe { name: "OBOR", note: "Cahaya di tanganmu.", cost: [(Item::Kayu, 2), (Item::Serat, 1), (Item::Kayu, 0)], out: Some(Item::Obor), fire: false },
    Recipe { name: "BILAH FAJAR", note: "Senjata. Serangan 22 -> 42.", cost: [(Item::Kayu, 2), (Item::Batu, 2), (Item::Kristal, 1)], out: Some(Item::Bilah), fire: false },
    Recipe { name: "RAMUAN", note: "Pulihkan 45 nyawa.", cost: [(Item::Beri, 2), (Item::Kristal, 1), (Item::Kayu, 0)], out: Some(Item::Ramuan), fire: false },
    Recipe { name: "DAGING BAKAR", note: "Makanan. +38 kenyang.", cost: [(Item::Daging, 1), (Item::Kayu, 1), (Item::Kayu, 0)], out: Some(Item::DagingBakar), fire: false },
    Recipe { name: "API UNGGUN", note: "Titik pulih dan titik bangkit.", cost: [(Item::Kayu, 3), (Item::Batu, 2), (Item::Kayu, 0)], out: None, fire: true },
];

#[derive(Clone, Debug, PartialEq)]
pub struct Inventory {
    pub n: [u32; NI],
}

impl Default for Inventory {
    fn default() -> Self {
        Self::new()
    }
}

impl Inventory {
    pub fn new() -> Self {
        Self { n: [0; NI] }
    }

    pub fn add(&mut self, item: Item, count: u32) {
        self.n[item as usize] += count;
    }

    pub fn count(&self, item: Item) -> u32 {
        self.n[item as usize]
    }

    pub fn has(&self, item: Item, count: u32) -> bool {
        self.n[item as usize] >= count
    }

    pub fn take(&mut self, item: Item, count: u32) -> bool {
        if self.has(item, count) {
            self.n[item as usize] -= count;
            true
        } else {
            false
        }
    }

    pub fn can_craft(&self, r: &Recipe) -> bool {
        r.cost.iter().all(|(it, c)| *c == 0 || self.has(*it, *c))
    }

    /// Pakai resep: potong bahan, tambahkan hasil. `None` untuk resep tempat (api unggun).
    pub fn craft(&mut self, r: &Recipe) -> Option<Item> {
        if !self.can_craft(r) {
            return None;
        }
        for (it, c) in r.cost {
            self.take(it, c);
        }
        if let Some(out) = r.out {
            self.add(out, 1);
        }
        r.out
    }

    /// Makan/minum item yang bisa dikonsumsi. Hasil: (kenyang, nyawa).
    pub fn consume(&mut self, item: Item) -> Option<(f32, f32)> {
        if !item.edible() || !self.take(item, 1) {
            return None;
        }
        Some((item.food(), item.heal()))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Stats {
    pub hp: f32,
    pub max_hp: f32,
    pub hunger: f32,
    pub stamina: f32,
    pub level: u32,
    pub xp: f32,
}

impl Stats {
    pub fn new() -> Self {
        Self { hp: 100.0, max_hp: 100.0, hunger: 85.0, stamina: 100.0, level: 1, xp: 0.0 }
    }

    pub fn need(&self) -> f32 {
        40.0 + self.level as f32 * 25.0
    }

    /// Tambah pengalaman. `true` bila naik level.
    pub fn gain_xp(&mut self, xp: f32) -> bool {
        self.xp += xp;
        let mut up = false;
        while self.xp >= self.need() {
            self.xp -= self.need();
            self.level += 1;
            self.max_hp += 10.0;
            self.hp = (self.hp + 10.0).min(self.max_hp);
            up = true;
        }
        up
    }

    pub fn eat(&mut self, food: f32, heal: f32) {
        self.hunger = (self.hunger + food).min(100.0);
        self.hp = (self.hp + heal).min(self.max_hp);
    }

    /// Satu langkah waktu survival. `true` bila pemain tumbang.
    pub fn tick(&mut self, dt: f32, sprinting: bool) -> bool {
        self.hunger = (self.hunger - dt * 0.22).max(0.0);
        if sprinting {
            self.stamina = (self.stamina - dt * 14.0).max(0.0);
        } else {
            let rate = if self.hunger > 10.0 { 9.0 } else { 3.0 };
            self.stamina = (self.stamina + dt * rate).min(100.0);
        }
        if self.hunger <= 0.0 {
            self.hp = (self.hp - dt * 1.2).max(0.0);
        } else if self.hunger > 55.0 {
            self.hp = (self.hp + dt * 0.5).min(self.max_hp);
        }
        self.hp <= 0.0
    }

    /// Dipulihkan di titik bangkit.
    pub fn revive(&mut self) {
        self.hp = self.max_hp * 0.6;
        self.hunger = self.hunger.max(40.0);
        self.stamina = 100.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn craft_and_eat() {
        let mut inv = Inventory::new();
        inv.add(Item::Kayu, 3);
        inv.add(Item::Batu, 2);
        let fire = &RECIPES[4];
        assert!(inv.can_craft(fire));
        assert!(inv.craft(fire).is_none());
        assert_eq!(inv.count(Item::Kayu), 0);
        assert_eq!(inv.count(Item::Batu), 0);
        inv.add(Item::Beri, 2);
        let (food, _) = inv.consume(Item::Beri).unwrap();
        assert_eq!(food, 10.0);
        assert_eq!(inv.count(Item::Beri), 1);
    }

    #[test]
    fn survival_tick_and_level() {
        let mut s = Stats::new();
        let mut dead = false;
        for _ in 0..1000 {
            dead = s.tick(0.5, true);
        }
        assert!(s.hunger < 20.0);
        assert!(!dead || s.hp <= 0.0);
        assert!(s.gain_xp(100.0));
        assert!(s.level >= 2);
        assert!(s.max_hp > 100.0);
    }
}
