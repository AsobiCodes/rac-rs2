//! Positions in each upright silhouette. The engine tracks the nearest
//! distinct mesh vertices through the explosion and closing sequence.
use rac_engine::viewer::reveal::{
    finish::{labels, Detail},
    Assembly, Pattern,
};

pub(super) fn assembly(slot: u32, level: u8, pattern: Pattern) -> Assembly {
    Assembly {
        pattern,
        parts: labels(layout(slot), level),
        mesh: &[],
        mount: None,
    }
}
#[rustfmt::skip]
fn layout(slot: u32) -> [Detail; 4] {
    match slot {
        30 => [
            ("CREST", "Raised center ridge", "Split racing stripe", [27, 85, 28]),
            ("HALO", "Twin bands of light", "Fluted silver rim", [89, 76, 41]),
            ("INLAY", "Recessed side stripe", "Stepped inset", [30, 22, 25]),
            ("FIN", "Tapered lower edge", "Layered vanes", [81, 29, 25]),
        ],
        42 => [
            ("DOME", "Segmented upper shell", "Ribbed outer crown", [27, 85, 28]),
            ("BAND", "Encircling arc", "Double light band", [89, 76, 41]),
            ("DIAL", "Inset spiral", "Stacked discs", [30, 22, 25]),
            ("POD", "Round lower housing", "Faceted capsule", [81, 29, 25]),
        ],
        23 => [
            ("LENS", "Teardrop window", "Twin glass facets", [20, 88, 30]),
            ("SPINE", "Long upper ridge", "Staggered segments", [84, 68, 30]),
            ("PANEL", "Angled side inset", "Embossed outline", [35, 26, 17]),
            ("RING", "Slender light loop", "Nested outer rings", [95, 28, 30]),
        ],
        22 => [
            ("STAR", "Three-point crest", "Five-point emblem", [22, 78, 32]),
            ("WING", "Swept upper edge", "Two interlocking fins", [77, 80, 32]),
            ("DISC", "Recessed wheel", "Spiral grooves", [25, 24, 23]),
            ("TIP", "Chamfered corner", "Polished cap", [75, 20, 20]),
        ],
        45 => [
            ("ARC", "Upper field curve", "Twin field curves", [22, 78, 32]),
            ("RIM", "Radial segments", "Beaded outer edge", [77, 80, 32]),
            ("AURA", "Faint inner glow", "Pulsing light band", [25, 24, 23]),
            ("SEAL", "Round lower cap", "Faceted medallion", [75, 20, 20]),
        ],
        26 => [
            ("SHROUD", "Broad upper plate", "Twin offset panels", [27, 85, 28]),
            ("CROWN", "Raised arc", "Layered fan", [89, 76, 41]),
            ("BADGE", "Small side emblem", "Inlaid crest", [30, 22, 25]),
            ("VENT", "Slanted stripes", "Parallel light slots", [81, 29, 25]),
        ],
        41 => [
            ("CUFF", "Beveled upper edge", "Double trim", [22, 83, 27]),
            ("CAP", "Folded top panel", "Stepped cover", [80, 82, 30]),
            ("PAD", "Ridged palm piece", "Quilted surface", [15, 26, 29]),
            ("TILE", "Small corner plate", "Interlocked scales", [69, 18, 19]),
        ],
        16 => [
            ("CURL", "Horn-shaped trim", "Spiral accent", [27, 85, 28]),
            ("COIL", "Curved outer wrap", "Nested winding", [89, 76, 41]),
            ("GLYPH", "Small flock emblem", "Black fleece insignia", [30, 22, 25]),
            ("PEARL", "Luminous bead", "Twin glowing dots", [81, 29, 25]),
        ],
        32 => [
            ("ARCH", "Curved leg cover", "Segmented arch", [22, 83, 27]),
            ("EYE", "Glowing inset", "Split glass bead", [80, 82, 30]),
            ("CLASP", "Small outer hinge", "Double side tabs", [15, 26, 29]),
            ("TOE", "Tapered edge", "Jointed tip", [69, 18, 19]),
        ],
        24 => [
            ("SHELL", "Offset upper plate", "Stepped outer layer", [20, 88, 30]),
            ("BEACON", "Round guide light", "Triple light cluster", [84, 68, 30]),
            ("BAND", "Wide color stripe", "Split accent line", [35, 26, 17]),
            ("RIM", "Bright inner edge", "Double ring", [95, 28, 30]),
        ],
        31 => [
            ("WING", "Left shoulder arc", "Stacked side plates", [22, 78, 32]),
            ("VANE", "Right shoulder arc", "Split upper fin", [77, 80, 32]),
            ("LENS", "Small glass eye", "Optical halo", [25, 24, 23]),
            ("NODE", "Luminous joint", "Twin energy dots", [75, 20, 20]),
        ],
        29 => [
            ("CRUST", "Cracked upper layer", "Jagged ridge", [27, 85, 28]),
            ("FLOW", "Amber light trail", "Branching inlay", [89, 76, 41]),
            ("STONE", "Dark outer facet", "Polished rock face", [30, 22, 25]),
            ("EMBER", "Small orange window", "Cluster of red lights", [81, 29, 25]),
        ],
        _ => others(slot),
    }
}
#[rustfmt::skip]
fn others(slot: u32) -> [Detail; 4] {
    match slot {
        37 => [
            ("SHELL", "Rounded shell", "Overlapping armor", [27, 85, 28]),
            ("COLLAR", "Deep circular ridge", "Double fluted edge", [89, 76, 41]),
            ("ORB", "Inset sphere", "Cluster of beads", [30, 22, 25]),
            ("LOOP", "Curved lower bar", "Interlocking arcs", [81, 29, 25]),
        ],
        28 => [
            ("COIL", "Upper wave pattern", "Linked spirals", [22, 78, 32]),
            ("ARC", "Curved light strip", "Layered light waves", [77, 80, 32]),
            ("CELL", "Small clear window", "Prismatic core", [25, 24, 23]),
            ("FLARE", "Bright side accent", "Star-shaped accent", [75, 20, 20]),
        ],
        25 => [
            ("COWL", "Hooded upper arc", "Split shell", [20, 88, 30]),
            ("RING", "Floating light band", "Orbiting bands", [84, 68, 30]),
            ("DOME", "Curved glass inset", "Smoked glass cap", [35, 26, 17]),
            ("POD", "Round outer piece", "Stacked capsules", [95, 28, 30]),
        ],
        27 => [
            ("RIDGE", "Tall outer spine", "Stacked ribs", [20, 88, 30]),
            ("CLUSTER", "Round outer cells", "Honeycomb pattern", [84, 68, 30]),
            ("GUARD", "Angled lower plate", "Faceted edge", [35, 26, 17]),
            ("FIN", "Tapered side vane", "Swept twin vanes", [95, 28, 30]),
        ],
        9 => [
            ("ORBIT", "Upper conductor arc", "Layered arc lights", [22, 78, 32]),
            ("CONTACT", "Faceted edge piece", "Interleaved plates", [77, 80, 32]),
            ("LOOP", "Tilted inner ring", "Crossing light rings", [25, 24, 23]),
            ("HEART", "Electric blue core", "Violet energy pulse", [55, 49, 32]),
        ],
        12 => [
            ("CUFF", "Flared opening", "Segmented cuff", [22, 83, 27]),
            ("KNUCKLE", "Curved upper plate", "Overlapping arcs", [80, 82, 30]),
            ("SEAM", "Inset wrist band", "Split color band", [15, 26, 29]),
            ("PALM", "Raised center patch", "Textured inlay", [69, 18, 19]),
        ],
        14 => [
            ("EYE", "Glazed upper lens", "Prismatic window", [20, 88, 30]),
            ("RIDGE", "Long top rail", "Stepped crest", [84, 68, 30]),
            ("SCALE", "Curved side inset", "Layered side plates", [35, 26, 17]),
            ("TAIL", "Tapered edge", "Swept tail fins", [95, 28, 30]),
        ],
        17 => [
            ("CLASP", "Inset wrist tab", "Double latch", [22, 83, 27]),
            ("MIRROR", "Flat glass plate", "Prismatic surface", [80, 82, 30]),
            ("BAND", "Thick wrist trim", "Parallel bands", [15, 26, 29]),
            ("PAD", "Rounded inset", "Diamond texture", [69, 18, 19]),
        ],
        18 => [
            ("SPARK", "Small energy bead", "Glowing twin beads", [22, 83, 27]),
            ("TALON", "Curved outer prong", "Layered claw tips", [80, 82, 30]),
            ("BRACE", "Swept lower plate", "Split lower shell", [15, 26, 29]),
            ("ARC", "Glowing seam", "Branching stripe", [69, 18, 19]),
        ],
        53 => [
            ("CUFF", "Wide wrist guard", "Stacked wrist rings", [22, 83, 27]),
            ("KNUCKLE", "Rounded top plate", "Ribbed cap", [80, 82, 30]),
            ("RIB", "Lower support arc", "Interlocking ribs", [15, 26, 29]),
            ("PAD", "Soft inset", "Faceted plate", [69, 18, 19]),
        ],
        43 => [
            ("CREST", "Celestial engraving", "Constellation motif", [22, 78, 32]),
            ("STAR", "Small star inset", "Orbital star map", [77, 80, 32]),
            ("MOON", "Crescent trim", "Double crescent", [25, 24, 23]),
            ("HALO", "Outer luminous arc", "Segmented light band", [75, 20, 20]),
        ],
        44 => [
            ("SHROUD", "Raised upper deck", "Stacked edge rails", [20, 88, 30]),
            ("ARRAY", "Round cell pattern", "Honeycomb lattice", [84, 68, 30]),
            ("BADGE", "Inset side plate", "Embossed emblem", [35, 26, 17]),
            ("RIM", "Fluted edge", "Layered rings", [95, 28, 30]),
        ],
        10 => [
            ("JAW", "Angular upper hook", "Double bevel", [27, 85, 28]),
            ("CROWN", "Turned metal tip", "Faceted crest", [89, 76, 41]),
            ("INLAY", "Striped side trim", "Knurled pattern", [30, 22, 25]),
            ("HUB", "Round center boss", "Polished pivot", [81, 29, 25]),
        ],
        _ => unreachable!("only catalog items have upgrades"),
    }
}

#[test]
fn upgrade_r2_labels() {
    for w in super::catalog::WEAPONS {
        for step in 2..=10 {
            let a = labels(layout(w.slot), step);
            let b = labels(layout(w.slot), step + 1);
            for (p, n) in a.iter().zip(b) {
                assert_ne!(p.title, n.title);
                assert_ne!(p.detail, n.detail);
                assert!(p.title.len() <= 24 && p.detail.len() <= 26);
                let mut words = p.title.split_whitespace();
                assert_ne!(words.next(), words.next());
            }
        }
    }
}
