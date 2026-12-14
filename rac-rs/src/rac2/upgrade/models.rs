//! Decode the disc's gadget files on the world loader thread, once per run.
//! The remaining previews come from the resident level's class table.
use super::catalog::WEAPONS;
use rac_formats::{
    bytes::{span, u32_at, R},
    gamelayout::Game,
    level::{Level, Texture},
    mesh::Mesh,
    mobies::{self, FLAT_SLOT, KEY_MASK},
    wad,
};
use std::collections::HashMap;
use std::sync::OnceLock;

/// Private texture key spaces of the upgrade models (keys of the host texture table, not RAM addresses).
const CLASS_KEYS: u32 = 0x70_0000;
const TOOL_KEYS: u32 = 0x72_0000;

type Model = (Mesh, HashMap<u32, Texture>);
type Gadgets = HashMap<u32, Model>;
static GADGETS: OnceLock<Gadgets> = OnceLock::new();
fn wanted(cid: u32) -> bool {
    WEAPONS.iter().any(|w| w.forms.iter().any(|f| f.1 == cid))
}

// Each 20-byte directory entry gives the class, model sectors and audio
// sectors. The model sector starts with two absolute (byte offset, length)
// pairs for the compressed class and PIF2 list. Weapons use one atlas each.
fn gadget(data: &[u8], entry: &[u8], cid: u32) -> R<Model> {
    let p = u32_at(entry, 4)? as usize * 2048;
    let block = |i: usize| {
        let start = u32_at(data, p + i)? as usize;
        let size = u32_at(data, p + i + 4)? as usize;
        wad::decompress(span(data, start, size)?).map_err(|e| e.to_string())
    };
    let body = block(0)?;
    let pics = block(8)?;
    if u32_at(&pics, 0)? != 1 {
        return Err("unexpected atlas count".into());
    }
    let pos = u32_at(&pics, 4)? as usize;
    let header = span(&pics, pos, 32)?;
    if &header[..4] != b"2FIP" || u32_at(header, 16)? != 0x13 {
        return Err("unsupported preview atlas".into());
    }
    let w = u32_at(header, 8)? as usize;
    let h = u32_at(header, 12)? as usize;
    let tex = Texture::new(
        w,
        h,
        span(&pics, pos + 0x420, w * h)?,
        span(&pics, pos + 32, 1024)?,
    )?;
    let mut mesh = mobies::moby_class_for(Game::Rc2, &body, &[0; 16], cid)?.mesh;
    // Private slot per class, separate from the level and the live GS pool.
    let key = CLASS_KEYS | cid;
    for (k, _) in &mut mesh.faces {
        if *k & 0xffff != FLAT_SLOT {
            *k = (*k & !KEY_MASK) | key;
        }
    }
    Ok((mesh, HashMap::from([(key, tex)])))
}

// Class 0x47 in each level only supplies the skeleton. ARMOR.WAD
// entries 9..14 hold the six forms' actual packets and textures.
fn tools(iso: &str, l: &Level, bank: &mut Gadgets) -> R<()> {
    use rac_formats::rc2::armor::{armor, ARMOR_WAD};
    let entries = l.table(0x18, 32)?;
    let entry = entries
        .iter()
        .find(|e| u32_at(e, 4) == Ok(0x47))
        .ok_or("no tool skeleton")?;
    let off = u32_at(entry, 0)? as usize;
    let size = u32_at(&l.core, off + 0x28)? as usize;
    let skeleton = span(&l.core, off, size + 0x60)?;
    let mut data = rac_formats::rc2::level::read_file(iso, ARMOR_WAD)?;
    // The final sector is short on disc. The armor reader addresses whole sectors.
    data.resize(data.len().div_ceil(2048) * 2048, 0);
    for i in 0..6 {
        let (body, map, images) = armor(&data, 9 + i, skeleton)?;
        let mut mesh = mobies::moby_class_for(Game::Rc2, &body, &map, 0x47)?.mesh;
        let key = TOOL_KEYS + i as u32;
        for (k, _) in &mut mesh.faces {
            if *k & 0xffff != FLAT_SLOT {
                *k = (*k & !KEY_MASK) | key;
            }
        }
        let tex = images.into_iter().next().ok_or("missing tool atlas")?;
        bank.insert(0x6000 + i as u32, (mesh, HashMap::from([(key, tex)])));
    }
    Ok(())
}

fn archive(iso: &str, l: &Level) -> R<Gadgets> {
    let data = rac_formats::rc2::level::read_file(iso, "G/GADGET.WAD")?;
    let end = u32_at(&data, 0)? as usize;
    let mut bank = HashMap::new();
    for e in span(&data, 8, end.saturating_sub(8))?.chunks_exact(20) {
        let cid = u32_at(e, 0)?;
        if !wanted(cid) {
            continue;
        }
        match gadget(&data, e, cid) {
            Ok(m) => {
                bank.insert(cid, m);
            }
            Err(e) => eprintln!("upgrade: gadget {cid:#x}: {e}"),
        }
    }
    if let Err(e) = tools(iso, l, &mut bank) {
        eprintln!("upgrade: {e}");
    }
    bank.insert(0xed8, super::induction::model(false));
    bank.insert(0x259, super::induction::model(true));
    Ok(bank)
}

#[derive(Default)]
pub(crate) struct Bank {
    local: Gadgets,
}
impl Bank {
    pub fn load(
        iso: &str,
        l: &Level,
        classes: &crate::props::Classes,
        textures: &HashMap<u32, Texture>,
    ) -> Self {
        let cached = GADGETS.get_or_init(|| {
            archive(iso, l).unwrap_or_else(|e| {
                eprintln!("upgrade: {e}");
                HashMap::new()
            })
        });
        let mut bank = Self::default();
        for e in l.table(0x18, 32).unwrap_or_default() {
            let cid = u32_at(e, 4).unwrap_or_default();
            if !wanted(cid) || cached.contains_key(&cid) {
                continue;
            }
            let key = crate::props::class_id(u32_at(e, 0).unwrap_or_default());
            if let Some(mesh) = classes.meshes.get(&key) {
                bank.local.insert(cid, copy_model(mesh, textures));
            }
        }
        bank
    }
    pub fn prepare(&self, g: &mut rac_engine::viewer::Gpu, cid: u32) -> Option<u32> {
        g.ensure_posed_preview(cid.try_into().ok()?, false, || {
            let (m, t) = self.local.get(&cid).or_else(|| GADGETS.get()?.get(&cid))?;
            Some(copy_model(m, t))
        })
    }
}
fn copy_model(mesh: &Mesh, src: &HashMap<u32, Texture>) -> Model {
    let mut slots = HashMap::new();
    for &(k, _) in &mesh.faces {
        let key = k & KEY_MASK;
        if let Some(t) = src.get(&key) {
            slots.entry(key).or_insert_with(|| Texture {
                w: t.w,
                h: t.h,
                rgba: t.rgba.clone(),
            });
        }
    }
    (mesh.clone(), slots)
}

#[test]
fn upgrade_r2_disc_models() {
    for iso in std::env::var("RAC2_TEST_PREVIEW_DISCS")
        .unwrap_or_default()
        .split(';')
        .filter(|s| !s.is_empty())
    {
        let l = rac_formats::rc2::level::load_level(iso, 1).unwrap();
        let boot = rac_formats::rc2::level::load_level(iso, 0).unwrap();
        let mut bank = archive(iso, &boot).unwrap();
        for e in l.table(0x18, 32).unwrap() {
            let cid = u32_at(e, 4).unwrap();
            let start = u32_at(e, 0).unwrap();
            if start != 0 && wanted(cid) && !bank.contains_key(&cid) {
                let mesh = mobies::moby_class_for(
                    l.game,
                    l.block(start as usize).unwrap(),
                    &e[16..32],
                    cid,
                )
                .unwrap_or_else(|e| panic!("class {cid:#x}: {e}"))
                .mesh;
                bank.insert(cid, (mesh, HashMap::new()));
            }
        }
        for w in WEAPONS {
            for &(_, cid, name) in w.forms {
                let (mesh, _) = bank
                    .get(&cid)
                    .unwrap_or_else(|| panic!("{name} missing on {iso}"));
                assert!(!mesh.faces.is_empty(), "{name} empty");
                assert!(mesh.positions.iter().flatten().all(|v| v.is_finite()));
            }
        }
    }
}
