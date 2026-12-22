//! Who the pet is: names, lines and art. Spidey's app holds every pet and one is chosen at a time;
//! `--features pig` or `bunny` builds that pet alone, under its own `ID`, so the apps can run side by side.
use crate::sprite::{self, Act, Frame};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

/// Something to say, and the act that goes with it (Act::None for pets without acts).
pub type Line = (&'static str, Act);

#[cfg_attr(feature = "solo", allow(dead_code))] // a pet alone has no window to show its name in
pub struct Skin {
    pub key: &'static str, // in pet.txt
    pub name: &'static str,
    pub about: &'static str,
    pub add: &'static str,
    pub remove: &'static str,
    pub states: [&'static str; 7], // names of pet::ALL
    pub think: &'static str,
    pub done: &'static str,
    pub error: &'static str,
    pub poke: &'static [Line],
    pub chat: &'static [Line], // said now and then, unasked
    pub hello: Line,
    pub full: &'static str,
    pub biggest: &'static str,
    pub smallest: &'static str,
    pub bigger: &'static str,
    pub smaller: &'static str,
    pub lively: bool, // hops instead of walking, uses no silk, and plays acts, also between lines
    pub rope: [u8; 3], // BGR
    pub web: bool,     // a web shows where the strand sticks
    pub fine: i32, // grid pixels per sprite pixel
    pub grid: fn(Frame) -> Vec<u8>,
    pub colour: fn(u8) -> Option<[u8; 4]>,
    pub keep: &'static [u8], // grid colours the colour slider leaves alone
    pub hue: u16,            // of its main colour, in degrees: where the slider starts
    pub top: i32, // sprite row above which the bubble sits
    pub face: (i32, i32, i32), // in the grid, for the tray icon: left, top, side
}

#[cfg(not(feature = "solo"))]
mod app {
    pub const ID: &str = "SpideyPet";
    pub const APP: &str = "Spidey";
    pub static PETS: [&super::Skin; 3] = [&super::SPIDER, &super::PIG, &super::BUNNY];
}
#[cfg(feature = "pig")]
mod app {
    pub const ID: &str = "UtItPet";
    pub const APP: &str = "Ụt Ịt";
    pub static PETS: [&super::Skin; 1] = [&super::PIG];
}
#[cfg(feature = "bunny")]
mod app {
    pub const ID: &str = "BeBongPet";
    pub const APP: &str = "Bé Bông";
    pub static PETS: [&super::Skin; 1] = [&super::BUNNY];
}
pub use app::*;

static NOW: AtomicUsize = AtomicUsize::new(0);

pub fn chosen() -> usize {
    NOW.load(Relaxed)
}
pub fn now() -> &'static Skin {
    PETS[chosen()]
}
pub fn choose(i: usize) {
    NOW.store(i.min(PETS.len() - 1), Relaxed);
}

#[cfg(not(feature = "solo"))]
static SPIDER: Skin = Skin {
    key: "spider",
    name: "Spidey",
    about: "Nhện đu tơ, siêu ngầu",
    add: "Thêm một con nhện",
    remove: "Cất con nhện này",
    states: ["Nghỉ", "Đi dạo", "Đang nghĩ", "Xong", "Lỗi", "Nhấp (giật mình)", "Treo trên tơ"],
    think: "Để tôi nghĩ…",
    done: "Xong rồi!",
    error: "Ối, lỗi rồi…",
    poke: &[("Ê, nhột!", Act::None)],
    chat: &[
        ("Đói meo rồi sếp ơi!", Act::None),
        ("Thèm trà sữa ghê!", Act::None),
        ("Đu một vòng cho khoẻ!", Act::None),
        ("Sếp uống nước đi!", Act::None),
        ("Mỏi cả tám chân…", Act::None),
        ("Nghỉ mắt chút nha sếp!", Act::None),
        ("Có gì ăn không ta?", Act::None),
        ("Dệt mạng xong, đi chơi!", Act::None),
    ],
    hello: ("Chào sếp!", Act::None),
    full: "Đủ rồi sếp!",
    biggest: "To nhất rồi!",
    smallest: "Nhỏ nhất rồi!",
    bigger: "To lên nào!",
    smaller: "Nhỏ lại nè!",
    lively: false,
    rope: [0xe6, 0xd1, 0xc9], // #C9D1E6
    web: true,
    fine: 1,
    grid: sprite::spider::grid,
    colour: sprite::spider::colour,
    keep: b"KWS",
    hue: 352,
    top: 11,
    face: sprite::spider::FACE,
};

#[cfg(any(not(feature = "solo"), feature = "pig"))]
static PIG: Skin = Skin {
    key: "pig",
    name: "Ụt Ịt",
    about: "Lợn hồng, lúc nào cũng đói",
    add: "Thêm một chú lợn",
    remove: "Cất chú lợn này",
    states: ["Nghỉ", "Đi dạo", "Ngẫm nghĩ", "Vui mừng", "Buồn thiu", "Giật mình", "Đu dây"],
    think: "Ụt ịt… để lợn nghĩ…",
    done: "Ụt ịt! Xong rồi!",
    error: "Éc éc! Hỏng rồi…",
    poke: &[("Ụt ịt!", Act::None), ("Éc éc! Nhột!", Act::None), ("Ủn ỉn~", Act::None), ("Ụt ụt ịt?", Act::None), ("Khịt khịt!", Act::None), ("Đừng véo má lợn!", Act::None)],
    chat: &[
        ("Đói quá, ụt ịt…", Act::None),
        ("Thèm trà sữa ghê!", Act::None),
        ("Trà sữa full topping nha!", Act::None),
        ("Bụng kêu ột ột…", Act::None),
        ("Hôm nay ăn gì ta?", Act::None),
        ("Thèm gà rán quá!", Act::None),
        ("Đi ăn lẩu hông?", Act::None),
        ("Cho lợn miếng bánh đi~", Act::None),
        ("Ít đường, nhiều trân châu!", Act::None),
        ("Lợn không béo, lợn mũm mĩm!", Act::None),
        ("Buồn ngủ quá… khò khò", Act::None),
        ("Ăn xong rồi mình ngủ nha!", Act::None),
        ("Uống nước đi nè, ụt ịt!", Act::None),
        ("Nghỉ mắt xíu đi bạn ơi!", Act::None),
        ("Ngồi thẳng lưng lên nào!", Act::None),
        ("Ủn ỉn… chơi với lợn đi!", Act::None),
    ],
    hello: ("Ủn ỉn! Chào bạn!", Act::None),
    full: "Éc! Chuồng chật rồi!",
    biggest: "Ụt ịt, no căng rồi!",
    smallest: "Éc, bé tí rồi!",
    bigger: "Ụt ịt, béo lên!",
    smaller: "Ụt ịt, ốm đi!",
    lively: false,
    rope: [0x66, 0xa5, 0xd9], // #D9A566
    web: false,
    fine: 1,
    grid: sprite::pig::grid,
    colour: sprite::pig::colour,
    keep: b"KWYS",
    hue: 341,
    top: 11,
    face: sprite::pig::FACE,
};

#[cfg(any(not(feature = "solo"), feature = "bunny"))]
static BUNNY: Skin = Skin {
    key: "bunny",
    name: "Bé Bông",
    about: "Thỏ sang chảnh, hay làm nũng",
    add: "Thêm một bé thỏ",
    remove: "Cất bé thỏ này",
    states: ["Nghỉ", "Nhảy đi chơi", "Mơ cà rốt", "Vui mừng", "Tủi thân", "Giật mình", "Đu dây"],
    think: "Để em nghĩ xíu nha~",
    done: "Xong rồi nè, khen em đi!",
    error: "Hức… hỏng mất rồi…",
    poke: &[
        ("Á, nhột em!", Act::Shy),
        ("Hí hí, thương ghê!", Act::Love),
        ("Xoa đầu em nữa đi~", Act::Plead),
        ("Nhẹ tay thôi, em quý lắm á!", Act::Wink),
        ("Ngại quá hà~", Act::Shy),
    ],
    chat: &[
        ("Bụng em kêu rột rột…", Act::Hungry),
        ("Đói xỉu luôn á~", Act::Hungry),
        ("Thèm trà sữa, ít đường nha!", Act::Hungry),
        ("Cà rốt là chân ái!", Act::Carrot),
        ("Nhoàm nhoàm, ngon ghê~", Act::Carrot),
        ("Cho bạn cắn một miếng nè!", Act::Carrot),
        ("Cưng em đi mà~", Act::Plead),
        ("Dỗ em đi… nha nha?", Act::Plead),
        ("Đừng lơ em nha, em dỗi đó!", Act::Plead),
        ("Ôm em một cái thôi~", Act::Plead),
        ("Tim em rung rinh nè!", Act::Love),
        ("Thương bạn nhất luôn!", Act::Love),
        ("Woa, lấp lánh quá đi!", Act::Star),
        ("Đi shopping hông?", Act::Star),
        ("Mua cho em nha~", Act::Shiny),
        ("Nhìn em nè, xinh hông?", Act::Shiny),
        ("Kim cương hợp em ghê~", Act::Wink),
        ("Sang chảnh xíu thôi à!", Act::Wink),
        ("Đừng nhìn em hoài mà~", Act::Shy),
        ("Uống nước đi, em lo á!", Act::Love),
        ("Spidey nhắn tim cho em nè!", Act::Phone),
        ("Ơ, anh Nhện nhắn tin nè~", Act::Phone),
        ("Đọc xong tim em rớt luôn!", Act::Phone),
    ],
    hello: ("Hé lô, nhớ em hông?", Act::Shiny),
    full: "Chật quá, em dỗi á!",
    biggest: "Hứ, em đâu có mập!",
    smallest: "Bé xíu xiu luôn nè!",
    bigger: "Em lớn thêm nè~",
    smaller: "Em nhỏ xinh lại nha~",
    lively: true,
    rope: [0xd6, 0xc6, 0xff], // #FFC6D6
    web: false,
    fine: sprite::bunny::FINE,
    grid: sprite::bunny::grid,
    colour: sprite::bunny::colour,
    keep: b"WHhjYyuGgaDdqLRrAVUTtxSs1234", // hearts, stars, jewel, carrot, tears, phone, Spidey
    hue: 340,
    top: 4,
    face: sprite::bunny::FACE,
};

/// A line from the list, never the one said last.
pub fn pick(lines: &'static [Line], unit: f32, last: &str) -> Line {
    let i = (unit * lines.len() as f32) as usize % lines.len();
    if lines[i].0 == last { lines[(i + 1) % lines.len()] } else { lines[i] }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_never_repeated_back_to_back() {
        for s in PETS {
            let mut last = "";
            for i in 0..200 {
                let line = pick(s.chat, (i * 7 % 200) as f32 / 200.0, last);
                assert_ne!(line.0, last);
                last = line.0;
            }
            assert_eq!(pick(s.chat, 1.0, ""), s.chat[0], "unit 1.0 stays in range");
        }
    }
}
