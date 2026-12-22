//! The room each letter takes in the fonts that drawings commonly name. Text
//! in one of them that this computer does not have is drawn in another font,
//! and with this it keeps the length its author saw, letter by letter.
//!
//! `known_fonts.bin` holds them. The ignored test `write_the_table` below adds
//! others, measured on a computer that has them.

use std::collections::HashMap;
use std::io::Read;
use std::sync::OnceLock;

use super::lff::Glyph;
use super::sysfont;

static DATA: &[u8] = include_bytes!("../../../../assets/fonts/known_fonts.bin");

/// Steps to a glyph unit (a ninth of the text height) of the blank before and
/// after a letter's ink, and the one of a letter without ink.
const BLANK_STEPS: f32 = 20.0;
const NO_INK: i8 = i8::MIN;

/// A font whose letters the table holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KnownFont {
    at: u16,
    /// Its letters are outlines, not the strokes of an SHX font.
    pub is_typeface: bool,
    /// They are those of an italic.
    pub is_italic: bool,
}

/// What a letter takes along the line, in glyph units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    pub advance: f32,
    /// Where its ink starts and ends.
    pub ink: Option<[f32; 2]>,
}

/// How the letter of another font moves along the line into that room: its
/// points times `scale` plus `shift`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    pub scale: f32,
    pub shift: f32,
    pub advance: f32,
    /// The letter is a blank in the font.
    pub is_blank: bool,
}

struct Table {
    characters: HashMap<char, usize>,
    fonts: HashMap<String, KnownFont>,
    /// By font, the glyph units an advance counts in.
    units: Vec<f32>,
    /// By font, then by character; 0 for one the font lacks.
    advances: Vec<u16>,
    before: Vec<i8>,
    after: Vec<i8>,
}

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut data = Vec::new();
        flate2::read::ZlibDecoder::new(DATA)
            .read_to_end(&mut data)
            .expect("the table comes with the program");
        read(&data).expect("the table comes with the program")
    })
}

/// The number of characters and their codes; that of names, each with its
/// length and its font; that of fonts and their units; then the advances and
/// the blanks before and after, font by font. Numbers take two bytes, units
/// four, the low one first.
fn read(data: &[u8]) -> Option<Table> {
    fn take<'a>(rest: &mut &'a [u8], len: usize) -> Option<&'a [u8]> {
        let (head, tail) = rest.split_at_checked(len)?;
        *rest = tail;
        Some(head)
    }
    fn numbers(rest: &mut &[u8], count: usize) -> Option<Vec<u16>> {
        let bytes = take(rest, 2 * count)?.chunks_exact(2);
        Some(bytes.map(|b| u16::from_le_bytes([b[0], b[1]])).collect())
    }
    let mut rest = data;
    let one = |rest: &mut &[u8]| numbers(rest, 1).map(|n| n[0]);
    let count = usize::from(one(&mut rest)?);
    let codes = numbers(&mut rest, count)?;
    let characters = codes.iter().zip(0..);
    let characters =
        characters.filter_map(|(code, at)| Some((char::from_u32((*code).into())?, at)));
    let mut names = HashMap::new();
    for _ in 0..one(&mut rest)? {
        let len = usize::from(take(&mut rest, 1)?[0]);
        let name = std::str::from_utf8(take(&mut rest, len)?).ok()?.to_string();
        let font = KnownFont {
            at: one(&mut rest)?,
            is_typeface: !name.ends_with(".shx"),
            is_italic: sysfont::split_style(&name).2,
        };
        names.insert(name, font);
    }
    let fonts = usize::from(one(&mut rest)?);
    let units = take(&mut rest, 4 * fonts)?.chunks_exact(4);
    let units = units
        .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .collect();
    let cells = fonts * count;
    let advances = numbers(&mut rest, cells)?;
    let mut blanks = || Some(take(&mut rest, cells)?.iter().map(|b| *b as i8).collect());
    Some(Table {
        characters: characters.collect(),
        fonts: names,
        units,
        advances,
        before: blanks()?,
        after: blanks()?,
    })
}

/// The font a name means, as [`Face::resolve`](super::font_face::Face::resolve)
/// takes it: an SHX file, a typeface with the style of a
/// [`styled_family`](sysfont::styled_family) name, or the bare name of either
/// kind of font file.
pub fn find(name: &str) -> Option<KnownFont> {
    let fonts = &table().fonts;
    let name = name.to_lowercase();
    // A bare name is that of an SHX file first; one with a style, if an empty
    // one, is a typeface. A style it has no face for takes the room of the
    // regular one.
    let (base, ..) = sysfont::split_style(&name);
    let is_file = !name.contains(sysfont::STYLE_SEP);
    let file = is_file.then(|| fonts.get(&format!("{name}.shx"))).flatten();
    let typeface = || fonts.get(&name).or_else(|| fonts.get(base));
    file.or_else(typeface)
        .or_else(|| fonts.get(&format!("{base}.ttf")))
        .copied()
}

/// The SHX font `name`, without its extension.
pub fn shx(name: &str) -> Option<KnownFont> {
    table()
        .fonts
        .get(&format!("{}.shx", name.to_lowercase()))
        .copied()
}

/// The characters the table has a room for.
pub fn characters() -> impl Iterator<Item = char> {
    table().characters.keys().copied()
}

impl KnownFont {
    /// Whether it has `ch`; `None` for a character the table leaves out.
    pub fn has(self, ch: char) -> Option<bool> {
        table()
            .characters
            .contains_key(&ch)
            .then(|| self.room(ch).is_some())
    }

    fn room(self, ch: char) -> Option<Room> {
        let table = table();
        let font = usize::from(self.at);
        let at = font * table.characters.len() + table.characters.get(&ch)?;
        let advance = f32::from(*table.advances.get(at)?) * table.units[font];
        let [before, after] = [table.before[at], table.after[at]];
        let blank = |blank: i8| f32::from(blank) / BLANK_STEPS;
        (advance > 0.0).then(|| Room {
            advance,
            ink: (before != NO_INK).then(|| [blank(before), advance - blank(after)]),
        })
    }

    /// The advance of its blank.
    pub fn space(self) -> Option<f32> {
        self.room(' ').map(|room| room.advance)
    }

    /// How `glyph`, the one another font draws `ch` with, takes its room here,
    /// scaled to its ink. A letter of outlines far from the `usual` scale of
    /// its font has another shape there, and stays nearer to it: a bar that
    /// draws for a loop would grow into a block, and the stem of a `1` with a
    /// foot shrink to a hair. An SHX font shows a `ch` it lacks as it is, in
    /// the room of its `?`.
    pub fn fit(self, ch: char, glyph: &Glyph, usual: Option<f32>) -> Option<Fit> {
        let Some(Room { advance, ink }) = self.room(ch) else {
            let is_marked = !self.is_typeface && !super::ttf_glyph::is_full_width(ch);
            let Room { advance, .. } = self.room('?').filter(|_| is_marked)?;
            return Some(Fit {
                scale: 1.0,
                shift: 0.0,
                advance,
                is_blank: false,
            });
        };
        let points = glyph.strokes.iter().flatten().chain(&glyph.fill_tris);
        let (from, to) = points.fold((f32::INFINITY, f32::NEG_INFINITY), |(from, to), p| {
            (from.min(p[0]), to.max(p[0]))
        });
        let (Some([left, right]), true) = (ink, from <= to) else {
            return Some(Fit {
                scale: 1.0,
                shift: 0.0,
                advance,
                is_blank: ink.is_none(),
            });
        };
        let width = to - from;
        let scale = match ((right - left) / width, usual) {
            _ if width <= 0.1 => 1.0,
            // As wide as its room holds, half a unit from each side.
            (scale, Some(usual)) if scale < 0.7 * usual => {
                scale.max((0.85 * usual).min((advance - 1.0) / width))
            }
            (scale, Some(usual)) => scale.min(1.25 * usual),
            (scale, None) => scale,
        };
        let scale = scale.max(0.25);
        let shift = (left + right - (from + to) * scale) / 2.0;
        Some(Fit {
            scale,
            shift,
            advance,
            is_blank: false,
        })
    }
}

impl Fit {
    pub fn place(self, glyph: &Glyph) -> Glyph {
        let glyph = match self.is_blank {
            true => Glyph::default(),
            false => glyph.moved(|p| [p[0] * self.scale + self.shift, p[1]]),
        };
        Glyph {
            advance: self.advance,
            ..glyph
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::font_face::Face;
    use crate::text::ttf_glyph::capital_units;
    use rayon::prelude::*;
    use std::collections::BTreeMap;
    use std::io::Write;

    /// A glyph of one stroke from `from` to `to`.
    fn stroke(from: f32, to: f32) -> Glyph {
        Glyph {
            strokes: vec![vec![[from, 0.0], [to, 9.0]]],
            advance: 7.0,
            ..Glyph::default()
        }
    }

    /// The L of `romans` starts further from its edge than the A, and neither
    /// touches the next letter.
    #[test]
    fn a_letter_takes_the_place_it_has_in_the_font() {
        let romans = find("ROMANS.SHX").unwrap();
        for (ch, ink, advance) in [('A', [1.0, 17.0], 18.0), ('L', [4.0, 16.0], 17.0)] {
            let glyph = romans
                .fit(ch, &stroke(-1.0, 3.0), None)
                .unwrap()
                .place(&stroke(-1.0, 3.0));
            let to_steps = |x: f32| x / 9.0 * 21.0;
            assert!(
                (to_steps(glyph.advance) - advance).abs() < 1e-3,
                "{ch}: {}",
                glyph.advance
            );
            for (point, x) in glyph.strokes[0].iter().zip(ink) {
                assert!(
                    (to_steps(point[0]) - x).abs() < 0.1,
                    "{ch}: {point:?} for {x}"
                );
            }
        }
    }

    /// The bar of another font's `I` is not stretched into its serifs, and a
    /// wide letter is not pressed into a line.
    #[test]
    fn a_letter_of_another_shape_keeps_its_middle() {
        let romans = find("romans.shx").unwrap();
        let middle = |glyph: &Glyph| (glyph.strokes[0][0][0] + glyph.strokes[0][1][0]) / 2.0;
        let bar = romans.fit('L', &stroke(2.0, 2.0), None).unwrap();
        assert_eq!(bar.scale, 1.0);
        let wide = romans.fit('I', &stroke(0.0, 8.0), None).unwrap();
        assert_eq!(wide.scale, 0.25);
        for (fit, glyph, ch) in [(bar, stroke(2.0, 2.0), 'L'), (wide, stroke(0.0, 8.0), 'I')] {
            let [from, to] = romans.room(ch).unwrap().ink.unwrap();
            assert!(
                (middle(&fit.place(&glyph)) - (from + to) / 2.0).abs() < 1e-3,
                "{ch}"
            );
        }
    }

    /// Outlines keep their stems about as thick as those of their neighbours.
    #[test]
    fn an_outline_of_another_shape_stays_near_the_usual_scale() {
        let gothic = find("Century Gothic").unwrap();
        let scale = |ch, width| {
            gothic
                .fit(ch, &stroke(0.0, width), Some(1.0))
                .unwrap()
                .scale
        };
        assert_eq!(scale('n', 1.0), 1.25);
        // Its `1` is a bar in a wide room, its `l` one in a narrow room.
        assert_eq!(scale('1', 5.0), 0.85);
        let room = gothic.room('l').unwrap();
        assert!(scale('l', 5.0) * 5.0 <= room.advance);
        // Any other takes its place to the point.
        let [from, to] = gothic.room('n').unwrap().ink.unwrap();
        assert!((scale('n', 5.0) * 5.0 - (to - from)).abs() < 1e-3);
    }

    /// The reference shows it in another font, but goes on from the end of `?`.
    #[test]
    fn a_letter_an_shx_font_lacks_takes_the_room_of_its_question_mark() {
        let romans = find("romans.shx").unwrap();
        assert_eq!(
            (romans.has('A'), romans.has('Œ'), romans.has('中')),
            (Some(true), Some(false), None)
        );
        let mark = romans.room('?').unwrap().advance;
        for ch in ['Œ', 'ạ'] {
            let fit = romans.fit(ch, &stroke(0.0, 8.0), None).unwrap();
            assert_eq!(
                (fit.scale, fit.shift, fit.advance),
                (1.0, 0.0, mark),
                "{ch}"
            );
        }
        assert_eq!(romans.fit('中', &stroke(0.0, 8.0), None), None);
        assert_eq!(
            find("Century Gothic")
                .unwrap()
                .fit('ạ', &stroke(0.0, 8.0), None),
            None
        );
    }

    /// An SHX font, a typeface of the same name and the file of one.
    #[test]
    fn a_font_is_found_by_any_name_a_drawing_gives_it() {
        let font = |name: &str| find(name).unwrap_or_else(|| panic!("{name}"));
        for name in ["RomanS", "romans.shx"] {
            assert!(!font(name).is_typeface, "{name}");
        }
        let typeface = font("RomanS\u{2}");
        assert!(typeface.is_typeface);
        assert_eq!(font("Arial Narrow"), font("ARIALN.TTF"));
        assert_eq!(font("Arial"), font("@Arial Unicode MS"));
        assert_ne!(font("Arial Narrow"), font("Arial Narrow\u{2}b"));
        // It has no bold of its own.
        assert_eq!(typeface, font("RomanS\u{2}b"));
        // The symbols of `gdt` are drawn at the size of OCS's own.
        for name in ["gdt", "gdt.shx", "nowhere", "nowhere.shx"] {
            assert!(find(name).is_none(), "{name}");
        }
    }

    /// The letters, signs and digits of the western scripts.
    fn western() -> Vec<char> {
        let runs = [
            ' '..='~',
            '\u{A0}'..='\u{17F}',
            '\u{384}'..='\u{3CE}',
            '\u{401}'..='\u{45F}',
            '\u{2010}'..='\u{2044}',
        ];
        let signs = "€№™\u{2126}←↑→↓∂∅∆√∞≈≠≤≥";
        runs.into_iter().flatten().chain(signs.chars()).collect()
    }

    /// A font by its letters: the units its advances count in, and for each
    /// character its advance and the blanks before and after its ink.
    #[derive(Clone, PartialEq)]
    struct Measured {
        unit: f32,
        letters: Vec<(u16, i8, i8)>,
    }

    fn measure(face: &Face, unit: f32) -> Measured {
        let letter = |ch: &char| {
            let (advance, ink) = match *ch {
                ' ' => (face.word_spacing(), None),
                ch => {
                    let glyph = face.own_glyph(ch)?;
                    let points = glyph.strokes.iter().flatten().chain(&glyph.fill_tris);
                    let ink = points
                        .map(|p| p[0])
                        .fold([f32::MAX, f32::MIN], |[from, to], x| {
                            [from.min(x), to.max(x)]
                        });
                    (glyph.advance, Some(ink).filter(|[from, to]| from <= to))
                }
            };
            let blank = |blank: f32| (blank * BLANK_STEPS).round().clamp(-127.0, 127.0) as i8;
            let [before, after] =
                ink.map_or([NO_INK; 2], |[from, to]| [from, advance - to].map(blank));
            Some(((advance / unit).round() as u16, before, after))
        };
        let letters = western()
            .iter()
            .map(|ch| letter(ch).unwrap_or_default())
            .collect();
        Measured { unit, letters }
    }

    /// Adds the fonts OCS_FONTS names, `;` between them, to the table: an SHX
    /// font by its path, a typeface by its name, installed or in the folder
    /// OCS_FONT_FOLDER.
    #[test]
    #[ignore = "writes assets/fonts/known_fonts.bin"]
    fn write_the_table() {
        let wanted = std::env::var("OCS_FONTS").expect("the names of the fonts");
        if let Some(folder) = std::env::var_os("OCS_FONT_FOLDER") {
            crate::text::font_repo::set_support_folders(vec![folder.into()]);
        }
        let measured: Vec<(String, Measured)> = wanted
            .split(';')
            .par_bridge()
            .flat_map_iter(|font| {
                let names = match crate::text::shx::font_metrics(font) {
                    // Its shapes scale their steps down, to thirds and quarters.
                    Some((above, _)) => vec![(font.to_string(), 9.0 / above as f32 / 24.0)],
                    None => typefaces(font),
                };
                names
                    .into_iter()
                    .map(|(name, unit)| (name.clone(), measure(&Face::resolve(&name), unit)))
            })
            .collect();
        let table = table();
        let count = western().len();
        assert!(
            table.units.is_empty() || table.characters.len() == count,
            "start it anew"
        );
        assert_eq!(
            western()
                .iter()
                .collect::<std::collections::HashSet<_>>()
                .len(),
            count
        );
        let mut names: BTreeMap<String, usize> = table
            .fonts
            .iter()
            .map(|(name, font)| (name.clone(), font.at.into()))
            .collect();
        let mut fonts: Vec<Measured> = table
            .units
            .iter()
            .zip(0..)
            .map(|(unit, font)| {
                let letter = |at| (table.advances[at], table.before[at], table.after[at]);
                Measured {
                    unit: *unit,
                    letters: (font * count..(font + 1) * count).map(letter).collect(),
                }
            })
            .collect();
        for (name, font) in measured {
            let at = fonts
                .iter()
                .position(|other| *other == font)
                .unwrap_or(fonts.len());
            if at == fonts.len() {
                fonts.push(font);
            }
            let name = name.rsplit(['/', '\\']).next().unwrap().to_lowercase();
            names.insert(name.trim_end_matches(sysfont::STYLE_SEP).to_string(), at);
        }
        for (file, family) in sysfont::font_files() {
            if let Some(at) = names.get(&family.to_lowercase()) {
                names.insert(file, *at);
            }
        }
        // Its letters are Arial's; it adds those of other scripts.
        for name in ["arial unicode ms", "@arial unicode ms"] {
            names.insert(name.to_string(), names["arial"]);
        }
        let packed = pack(&names, &fonts);
        println!(
            "{} fonts, {} names, {} bytes",
            fonts.len(),
            names.len(),
            packed.len()
        );
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/fonts/known_fonts.bin"
        );
        std::fs::write(path, packed).unwrap();
    }

    /// The faces of an installed family, each with the units it counts in.
    fn typefaces(family: &str) -> Vec<(String, f32)> {
        let Some(family) = sysfont::canonical_family_name(family) else {
            panic!("{family} is not here");
        };
        let styles = [(false, false), (true, false), (false, true), (true, true)];
        let names = styles.map(|(bold, italic)| sysfont::with_style(&family, bold, italic));
        let own = names
            .into_iter()
            .filter(|name| !sysfont::simulated(name).any());
        let unit = |name: &String| {
            sysfont::with_face(name, |face, index| 9.0 / capital_units(face, index)).unwrap()
        };
        own.map(|name| (name.clone(), unit(&name))).collect()
    }

    fn pack(names: &BTreeMap<String, usize>, fonts: &[Measured]) -> Vec<u8> {
        let mut data = Vec::new();
        let number = |value: usize, data: &mut Vec<u8>| {
            data.extend(u16::try_from(value).unwrap().to_le_bytes());
        };
        number(western().len(), &mut data);
        western()
            .iter()
            .for_each(|ch| number(*ch as usize, &mut data));
        number(names.len(), &mut data);
        for (name, at) in names {
            data.push(name.len() as u8);
            data.extend(name.as_bytes());
            number(*at, &mut data);
        }
        number(fonts.len(), &mut data);
        fonts
            .iter()
            .for_each(|font| data.extend(font.unit.to_le_bytes()));
        let letters = || fonts.iter().flat_map(|font| &font.letters);
        letters().for_each(|letter| data.extend(letter.0.to_le_bytes()));
        data.extend(letters().map(|letter| letter.1 as u8));
        data.extend(letters().map(|letter| letter.2 as u8));
        let mut file = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
        file.write_all(&data).unwrap();
        file.finish().unwrap()
    }
}
