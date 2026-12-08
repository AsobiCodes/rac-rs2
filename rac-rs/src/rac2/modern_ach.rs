//! [PC] [b55 N5] R&C2's modern pause menu Achievements page: the pause shell (tab bar inert), one card per achievement (grade strip,
//! name over description, grade over status), a window of 5 cards that follows the focus, a scroll bar, a banner card in a cheated
//! session. R&C1's look (`rac1/modern_menu/pause_ach.rs`, `pause_host/ach.rs`); the engine hands the rows (`achievements::list_view`)
//! and keeps the focus (`achievements::cursor`). Pure builders: facts in, a `PageScreen` and the card texts out. The host
//! (`host/screens.rs draw`, one marked line each) draws it while the list is open over the pause root; the keys and the pad are in
//! `ach.rs`. Words: R&C1's PC words (not retail text).
use crate::modern_pages::{self, Look};
use crate::modern_screen::{Facts, Kind};
use rac_engine::achievements::{Grade, ListView, RowView};
use rac_engine::ui::kit::data::{Hint, HintKind};
use rac_engine::ui::kit::page::{MenuButton, PageLayout, PageRow, PageScreen, Panel, PanelBox, Stat, PANEL_PAD};
use rac_engine::ui::prim::{Align, Border, FontRole, Prim, Rect, Rgba, TextRun};
use rac_engine::ui::theme::{ACCENT, HAIRLINE, SCROLLBAR, TEXT_BODY, TEXT_DISABLED, TEXT_MUTED, WHITE};
use rac_engine::ui::T5;

pub const CAPTION: T5 = ["Achievements", "Succ\u{e8}s", "Erfolge", "Logros", "Obiettivi"];
pub const BANNER: T5 = [
	"Achievements are off for this session: Debug mode was on",
	"Succ\u{e8}s d\u{e9}sactiv\u{e9}s pour cette session : le mode Debug \u{e9}tait activ\u{e9}",
	"Erfolge sind in dieser Sitzung aus: Der Debug-Modus war an",
	"Logros desactivados en esta sesi\u{f3}n: el modo Debug estaba activado",
	"Obiettivi disattivati in questa sessione: la modalit\u{e0} Debug era attiva",
];
/// [b59 S] Review R2: the banner when the F9 quick save has no own-play marker (written before build 58 or in a cheated session).
pub const BANNER_OLD_SAVE: T5 = [
	"Achievements are off for this session: this quick save has no own-play mark (older version or cheats)",
	"Succ\u{e8}s d\u{e9}sactiv\u{e9}s pour cette session : cette sauvegarde rapide n'a pas de marque de jeu propre (ancienne version ou triche)",
	"Erfolge sind in dieser Sitzung aus: Dieser Schnellspeicher hat keine Eigenspiel-Markierung (\u{e4}ltere Version oder Cheats)",
	"Logros desactivados en esta sesi\u{f3}n: esta partida r\u{e1}pida no tiene marca de juego propio (versi\u{f3}n anterior o trucos)",
	"Obiettivi disattivati in questa sessione: questo salvataggio rapido non ha il segno di gioco proprio (versione precedente o trucchi)",
];
/// [b60 S] Review R7: the banner when the session started from a saved state that is not the player's own quick save.
pub const BANNER_STATE: T5 = [
	"Achievements are off for this session: it started from a saved state",
	"Succ\u{e8}s d\u{e9}sactiv\u{e9}s pour cette session : elle a d\u{e9}marr\u{e9} depuis un \u{e9}tat sauvegard\u{e9}",
	"Erfolge sind in dieser Sitzung aus: Sie wurde aus einem gespeicherten Stand gestartet",
	"Logros desactivados en esta sesi\u{f3}n: empez\u{f3} desde un estado guardado",
	"Obiettivi disattivati in questa sessione: \u{e8} partita da uno stato salvato",
];
/// [b60 S] The banner text for a cheat cause (one value for the page; the classic overlay reads the same cause).
pub fn banner_for(cause: rac_engine::achievements::CheatCause) -> &'static T5 {
	use rac_engine::achievements::CheatCause as C;
	match cause {
		C::OldSave => &BANNER_OLD_SAVE,
		C::Other => &BANNER_STATE,
		_ => &BANNER,
	}
}
pub const LOCKED: T5 = ["Locked", "Verrouill\u{e9}", "Gesperrt", "Bloqueado", "Bloccato"];
pub const UNLOCKED: T5 = ["Unlocked", "D\u{e9}bloqu\u{e9}", "Freigeschaltet", "Desbloqueado", "Sbloccato"];
pub const HIDDEN_NAME: T5 = ["Hidden achievement", "Succ\u{e8}s cach\u{e9}", "Verborgener Erfolg", "Logro oculto", "Obiettivo nascosto"];
pub const HIDDEN_DESC: T5 = ["Keep playing to find out", "Continuez \u{e0} jouer pour le d\u{e9}couvrir", "Spiel weiter, um es herauszufinden", "Sigue jugando para descubrirlo", "Continua a giocare per scoprirlo"];
pub const GRADES: [T5; 4] = [
	["Bronze", "Bronze", "Bronze", "Bronce", "Bronzo"],
	["Silver", "Argent", "Silber", "Plata", "Argento"],
	["Gold", "Or", "Gold", "Oro", "Oro"],
	["Platinum", "Platine", "Platin", "Platino", "Platino"],
];
/// The extra tab button under the game's rows that opens the list (a mouse click; the keyboard has F6).
pub const TAB: T5 = CAPTION;

/// Cards the panel holds (the kit's 80 px cards); the banner takes one of them.
pub const CARDS: usize = 5;

/// One visible card's own texts (drawn over the kit's card by `with_ach`).
#[derive(Clone, Debug, PartialEq)]
pub struct AchCard {
	pub index: usize,
	pub name: String,
	pub desc: String,
	pub grade: [f32; 3],
	pub unlocked: bool,
	/// [b100 R2b] counter fraction of a locked entry (Modern 2.0 draws a bar).
	pub progress: Option<f32>,
}

/// The page's state as built: what the host scrolls and what it draws over the kit's cards.
#[derive(Clone, Debug, PartialEq)]
pub struct AchBuilt {
	/// All rows of the list.
	pub n: usize,
	pub first: usize,
	pub focus: usize,
	/// Achievement cards the panel shows (CARDS less the banner).
	pub page: usize,
	pub banner: Option<String>,
	pub cards: Vec<AchCard>,
}

impl AchBuilt {
	/// The panel item (kit card index) of list row `i`, if it is visible.
	pub fn item_of(&self, i: usize) -> Option<usize> {
		let k = self.cards.iter().position(|c| c.index == i)?;
		Some(k + usize::from(self.banner.is_some()))
	}
}

fn grade_index(g: Grade) -> usize {
	match g {
		Grade::Bronze => 0,
		Grade::Silver => 1,
		Grade::Gold => 2,
		Grade::Platinum => 3,
	}
}

/// The status column: the unlock date, the counter, or Unlocked / Locked.
pub fn status(r: &RowView, lang: usize) -> String {
	if r.unlocked {
		if r.at > 0 {
			rac_engine::achievements::unix_to_iso(r.at)[..10].to_string()
		} else {
			modern_pages::word(&UNLOCKED, lang).to_string()
		}
	} else if r.max > 0 {
		format!("{} / {}", r.progress, r.max)
	} else {
		modern_pages::word(&LOCKED, lang).to_string()
	}
}

/// The card texts of row `i`: a hidden locked entry keeps its secret.
fn card_of(i: usize, r: &RowView, lang: usize) -> AchCard {
	let w = |t: &T5| modern_pages::word(t, lang).to_string();
	let (name, desc) = if r.masked { (w(&HIDDEN_NAME), w(&HIDDEN_DESC)) } else { (r.name.to_string(), r.desc.to_string()) };
	AchCard { index: i, name, desc, grade: r.grade.colour(), unlocked: r.unlocked, progress: (!r.unlocked && r.max > 0).then(|| r.progress as f32 / r.max as f32) }
}

/// The page for the open list over the pause root `f` (its tab bar stays, inert). `focus` / `first` = `achievements::cursor`.
pub fn screen(f: &Facts, look: Look, view: &ListView, focus: usize, first: usize) -> (PageScreen, AchBuilt) {
	let lang = look.lang;
	let mut s = modern_pages::pause(f, look);
	s.menu = f.rows.iter().map(|t| MenuButton { text: t.clone(), selected: false, live: false }).collect();
	push_extra(&mut s.menu, f.kind, lang, false);
	let banner = view.cheated.then(|| modern_pages::word(banner_for(rac_engine::achievements::cheat_cause()), lang).to_string()); // [b59 S] R2
	let shown = CARDS - usize::from(banner.is_some());
	let n = view.rows.len();
	let focus = focus.min(n.saturating_sub(1));
	let first = rac_engine::achievements::window(first, focus, shown, n);
	let mut rows: Vec<PageRow> = banner.iter().map(|_| PageRow::default()).collect();
	let mut cards = Vec::new();
	for i in first..n.min(first + shown) {
		let r = &view.rows[i];
		let stat = Stat { label: modern_pages::word(&GRADES[grade_index(r.grade)], lang).to_string(), value: status(r, lang) };
		rows.push(PageRow { stats: vec![stat], selected: i == focus, dim: !r.unlocked, ..Default::default() });
		cards.push(card_of(i, r, lang));
	}
	let pct = if view.all > 0 { view.got * 100 / view.all } else { 0 };
	s.panel = Panel::Cards { caption: modern_pages::word(&CAPTION, lang).to_string(), side: format!("{} / {}  \u{b7}  {pct}%", view.got, view.all), cards: rows, extra: None };
	s.hints = vec![Hint { kind: modern_pages::back_kind(look.device), text: modern_pages::word(&modern_pages::BACK, lang).to_string() }];
	let built = AchBuilt { n, first, focus, page: shown, banner, cards };
	(s, built)
}

/// The page when the list is open over a pause root, else None (the host then draws the plain root).
pub fn page_for(f: &Facts, look: Look) -> Option<(PageScreen, AchBuilt)> {
	if f.kind != Kind::Pause || !rac_engine::achievements::is_open() {
		return None;
	}
	let view = rac_engine::achievements::list_view()?;
	let (focus, first) = rac_engine::achievements::cursor();
	Some(screen(f, look, &view, focus, first))
}

/// The extra tab button's index: right under the game's seven pause rows (the title's list has four entries, never this many).
pub fn is_extra(i: usize) -> bool {
	i == crate::modern_screen::PAUSE_IDS.len()
}

/// [b85 N] rac-rs2#22 ("Achievements appears and reappears when clicking any other menu item"): the extra tab was only on the root, so
/// it blinked in and out with every page change. Every pause page's tab bar (`modern_pages::pause`) carries it now; `live` = false on
/// the open list's own bar (inert). Only with the game's seven rows and the achievements on.
pub fn push_extra(menu: &mut Vec<MenuButton>, kind: Kind, lang: usize, live: bool) {
	if kind == Kind::Pause && rac_engine::achievements::available() && menu.len() == crate::modern_screen::PAUSE_IDS.len() {
		menu.push(MenuButton { text: modern_pages::word(&TAB, lang).to_string(), selected: false, live });
	}
}

/// What the host draws for the pause / title root `f` built as `root`: the open list's page (and its card texts), else the root with
/// the extra Achievements tab button under the game's rows (a click opens the list; F6 does too).
pub fn page(f: &Facts, look: Look, root: PageScreen) -> (PageScreen, Option<AchBuilt>) {
	if let Some((s, b)) = page_for(f, look) {
		note_built(&b);
		return (s, Some(b));
	}
	note_built_none();
	let mut s = root;
	if f.kind == Kind::Pause && rac_engine::achievements::available() && !s.menu.is_empty() && s.menu.len() == crate::modern_screen::PAUSE_IDS.len() {
		s.menu.push(MenuButton { text: modern_pages::word(&TAB, look.lang).to_string(), selected: false, live: true });
	}
	(s, None)
}

/// [b56 Q1] What the page showed last (for the mouse in `host/screens.rs`): rows in the window and the banner card in front.
static SHOWN: std::sync::Mutex<Option<(usize, usize, usize, bool)>> = std::sync::Mutex::new(None);

fn note_built(b: &AchBuilt) {
	*SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = Some((b.first, b.n, b.page, b.banner.is_some()));
}

fn note_built_none() {
	*SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// The open list is the page now (the mouse belongs to it).
fn up() -> Option<(usize, usize, usize, bool)> {
	let s = *SHOWN.lock().unwrap_or_else(|e| e.into_inner());
	s.filter(|_| rac_engine::achievements::is_open())
}

/// The list row a panel item (kit card index) is, if it is an achievement card.
fn row_of(item: usize, first: usize, n: usize, banner: bool) -> Option<usize> {
	let k = item.checked_sub(usize::from(banner))?;
	(first + k < n).then_some(first + k)
}

/// The mouse moved over `hit` while the page is up: the card under it takes the focus. True = the page is up (the tab bar's own hover
/// is inert then).
pub fn hover(hit: rac_engine::ui::kit::page::PageHit) -> bool {
	let Some((first, n, page, banner)) = up() else { return false };
	if let rac_engine::ui::kit::page::PageHit::Item(k) = hit {
		if let Some(i) = row_of(k, first, n, banner) {
			rac_engine::achievements::focus_on(i, page, n);
		}
	}
	true
}

/// A press while the page is up: left on a card focuses it, right closes the list (the game never sees it). True = taken.
pub fn click(left: bool, right: bool, hit: rac_engine::ui::kit::page::PageHit) -> bool {
	if up().is_none() {
		return false;
	}
	if right {
		rac_engine::achievements::close();
	} else if left {
		hover(hit);
	}
	true
}

/// The wheel while the page is up: three-card steps as notches, `y` > 0 scrolls up. True = taken.
pub fn wheel(y: f32) -> bool {
	let Some((_, n, page, _)) = up() else { return false };
	let d = if y > 0.0 { -1 } else if y < 0.0 { 1 } else { 0 };
	if d != 0 {
		rac_engine::achievements::move_focus(d, page, n);
	}
	true
}

fn rgba(c: [f32; 3], a: f32) -> Rgba {
	let u = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
	Rgba::rgba(u(c[0]), u(c[1]), u(c[2]), a)
}

fn text(x: f32, y: f32, role: FontRole, px: f32, colour: Rgba, max_w: f32, s: &str) -> Prim {
	Prim::Text(TextRun { x, y, role, px, colour, align: Align::Left, max_w, track: 0.0, text: if rac_engine::ui::skin::v2() { rac_engine::ui::inline::modern2(s) } else { s.to_string() } })
}

#[path = "modern2_ach.rs"]
mod ach2;

/// The width the stat column (grade over status) keeps free at a card's right.
const STAT_W: f32 = 170.0;

/// The page's own prims over the kit's cards: the banner, per card the grade strip and the name over the description, the scroll bar.
pub fn with_ach(mut prims: Vec<Prim>, layout: &PageLayout, a: &AchBuilt) -> Vec<Prim> {
	let Some(panel) = layout.panel.as_ref() else { return prims };
	if rac_engine::ui::skin::v2() {
		return ach2::with_ach(prims, panel, a);
	}
	if let (Some(words), Some(item)) = (&a.banner, panel.items.first()) {
		let r = item.rect;
		prims.push(Prim::RRect { rect: r, radius: 12.0, fill: ACCENT.tint(0.10), border: Some(Border { width: 1.5, colour: ACCENT }) });
		prims.push(text(r.x + PANEL_PAD, r.cy(), FontRole::SemiBold, 17.0, ACCENT, r.w - 2.0 * PANEL_PAD, words));
	}
	for c in &a.cards {
		let Some(item) = a.item_of(c.index).and_then(|k| panel.items.get(k)) else { continue };
		let r = item.rect;
		let (alpha, name, desc) = if c.unlocked { (1.0, WHITE, TEXT_BODY) } else { (0.35, TEXT_MUTED, TEXT_DISABLED) };
		prims.push(Prim::RRect { rect: Rect::new(r.x + 10.0, r.y + 14.0, 4.0, r.h - 28.0), radius: 2.0, fill: rgba(c.grade, alpha), border: None });
		let (mut x, mut w) = (r.x + PANEL_PAD + 8.0, r.w - 2.0 * PANEL_PAD - 8.0 - STAT_W);
		// [b56 Q1] The entry's icon (a circle, dimmed while locked) when the UI atlas holds it; the texts move right of it.
		let pic = crate::modern_ach_icons::id(c.index);
		if rac_engine::ui::images::has(pic) {
			let side = r.h - 24.0;
			prims.push(Prim::Image { rect: Rect::new(x, r.y + 12.0, side, side), id: pic, radius: side, tint: WHITE.tint(if c.unlocked { 1.0 } else { 0.4 }) });
			(x, w) = (x + side + 14.0, w - side - 14.0);
		}
		prims.push(text(x, r.cy() - 12.0, FontRole::Condensed, 22.0, name, w, &c.name));
		prims.push(text(x, r.cy() + 14.0, FontRole::Regular, 14.0, desc, w, &c.desc));
	}
	scroll_bar(&mut prims, panel, a);
	prims
}

fn scroll_bar(prims: &mut Vec<Prim>, panel: &PanelBox, a: &AchBuilt) {
	if a.n <= a.page {
		return;
	}
	let skip = usize::from(a.banner.is_some());
	let (Some(top), Some(last)) = (panel.items.get(skip), panel.items.last()) else { return };
	let (x, y0) = (top.rect.right() + 6.0, top.rect.y);
	let track = last.rect.bottom() - y0;
	let thumb = (track * a.page as f32 / a.n as f32).max(24.0).min(track);
	let y = y0 + (track - thumb) * a.first as f32 / (a.n - a.page) as f32;
	prims.push(Prim::RRect { rect: Rect::new(x, y0, 4.0, track), radius: 2.0, fill: HAIRLINE, border: None });
	prims.push(Prim::RRect { rect: Rect::new(x, y, 4.0, thumb), radius: 2.0, fill: SCROLLBAR, border: None });
}

#[cfg(test)]
mod tests {
	use super::*;
	use rac_engine::ui::font::FontMeasure;
	use rac_engine::ui::kit::page_draw;

	fn facts() -> Facts {
		Facts { kind: Kind::Pause, cur: 2, rows: (0..7).map(|i| format!("Row{i}")).collect(), site: "Site".into(), bolts: 12 }
	}

	fn list(cheated: bool) -> ListView {
		let rows = (0..12)
			.map(|i| RowView {
				name: "Name",
				desc: "Desc",
				grade: if i == 0 { Grade::Gold } else { Grade::Bronze },
				masked: i == 3,
				unlocked: i < 2,
				at: if i == 0 { 1_762_128_000 } else { 0 },
				progress: if i == 2 { 3 } else { 0 },
				max: if i == 2 { 10 } else { 0 },
			})
			.collect();
		ListView { rows, got: 2, all: 12, cheated }
	}

	/// [b60 S] R7: each cause has its own banner, in all five languages (none empty, all different).
	#[test]
	fn each_cheat_cause_has_its_own_banner_in_five_languages() {
		use rac_engine::achievements::CheatCause as C;
		for lang in 0..5 {
			let d = modern_pages::word(banner_for(C::Debug), lang);
			let o = modern_pages::word(banner_for(C::OldSave), lang);
			let s = modern_pages::word(banner_for(C::Other), lang);
			assert!(!d.is_empty() && !o.is_empty() && !s.is_empty());
			assert!(d != o && o != s && d != s, "language {lang}");
		}
		assert_eq!(banner_for(C::None).as_ptr(), BANNER.as_ptr());
	}

	fn cards(s: &PageScreen) -> &Vec<PageRow> {
		match &s.panel {
			Panel::Cards { cards, .. } => cards,
			_ => panic!("not a cards panel"),
		}
	}

	#[test]
	fn the_window_follows_the_focus_and_the_banner_takes_a_card() {
		let (s, b) = screen(&facts(), Look::default(), &list(false), 0, 0);
		assert_eq!((b.n, b.first, b.page, b.cards.len(), cards(&s).len()), (12, 0, 5, 5, 5));
		assert!(s.menu.iter().all(|m| !m.live && !m.selected), "the tab bar is inert");
		let (_, b) = screen(&facts(), Look::default(), &list(false), 9, 0);
		assert!(b.first + b.page > 9 && b.first <= 9, "focus 9 in the window {}..", b.first);
		let (s, b) = screen(&facts(), Look::default(), &list(true), 0, 0);
		assert_eq!((b.page, b.cards.len(), cards(&s).len()), (4, 4, 5));
		assert!(b.banner.is_some() && b.item_of(0) == Some(1));
		let (_, b) = screen(&facts(), Look::default(), &list(false), 99, 0);
		assert_eq!(b.focus, 11, "focus clamped to the list");
	}

	#[test]
	fn status_and_secrets() {
		let v = list(false);
		assert_eq!(status(&v.rows[0], 0), "2025-11-03");
		assert_eq!(status(&v.rows[1], 0), "Unlocked");
		assert_eq!(status(&v.rows[2], 0), "3 / 10");
		assert_eq!(status(&v.rows[4], 1), "Verrouill\u{e9}");
		let (_, b) = screen(&facts(), Look::default(), &v, 0, 0);
		assert_eq!(b.cards[3].name, "Hidden achievement", "a locked hidden entry keeps its secret");
		let (_, b) = screen(&facts(), Look { lang: 2, ..Look::default() }, &v, 0, 0);
		assert_eq!(b.cards[3].name, "Verborgener Erfolg");
	}

	#[test]
	fn every_card_of_the_2_0_page_answers_a_pointer_with_its_item() {
		// [b102 S2] the hover focus needs `PageLayout::hit` to name each card: probe the centre of every card in both skins.
		for v2 in [false, true] {
			let skin = if v2 { rac_engine::ui::skin::Skin::V2 } else { rac_engine::ui::skin::Skin::V1 };
			rac_engine::ui::skin::scoped(skin, || {
				let (s, _) = screen(&facts(), Look::default(), &list(false), 0, 0);
				let (layout, _) = page_draw::frame(&s, &FontMeasure);
				let panel = layout.panel.as_ref().unwrap();
				for (i, it) in panel.items.iter().enumerate() {
					let (x, y) = (it.rect.cx(), it.rect.cy());
					assert_eq!(layout.hit(&s, x, y), rac_engine::ui::kit::page::PageHit::Item(i), "skin v2={v2} card {i} at {x},{y}");
				}
			});
		}
	}

	#[test]
	fn the_page_lays_out_and_draws_its_card_texts() {
		let (s, b) = screen(&facts(), Look::default(), &list(false), 0, 0);
		let (layout, prims) = page_draw::frame(&s, &FontMeasure);
		let n0 = prims.len();
		let prims = with_ach(prims, &layout, &b);
		assert!(prims.len() > n0 + 5 * 3, "grade strip, name and description per card, plus the scroll bar");
	}

	#[test]
	fn card_items_map_to_rows_behind_the_banner() {
		assert_eq!(row_of(0, 4, 41, false), Some(4));
		assert_eq!(row_of(0, 4, 41, true), None, "the banner card is no row");
		assert_eq!(row_of(2, 4, 41, true), Some(5));
		assert_eq!(row_of(5, 38, 41, false), None, "past the last row");
	}

	#[test]
	fn the_list_is_a_page_only_over_the_pause_root_and_while_open() {
		rac_engine::achievements::close();
		assert!(page_for(&facts(), Look::default()).is_none());
		let mut t = facts();
		t.kind = Kind::Title;
		assert!(page_for(&t, Look::default()).is_none());
	}
}
