use crate::core::spec::{DeviceSilhouette, TopDpiLayout};

/// Logical base dimensions of the interactive ButtonMap stage before responsive scaling.
pub const BUTTON_MAP_W: f32 = 524.0;
pub const BUTTON_MAP_H: f32 = 404.0;
pub const BUTTON_MAP_CX: f32 = 262.0;
pub const BUTTON_MAP_TOP: f32 = 32.0;

pub struct CalloutSpec {
    pub slot_index: usize,
    pub tag: &'static str,
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub anchor_x: f32,
    pub anchor_y: f32,
}

impl CalloutSpec {
    pub fn adjusted_anchor(
        &self,
        silhouette: DeviceSilhouette,
        top_dpi: TopDpiLayout,
    ) -> (f32, f32) {
        match self.slot_index {
            6 => (BUTTON_MAP_CX - silhouette_side_x(silhouette), self.anchor_y),
            7 => (
                BUTTON_MAP_CX - silhouette_side_x(silhouette) + 1.0,
                self.anchor_y,
            ),
            4 if top_dpi == TopDpiLayout::BottomOnly => (BUTTON_MAP_CX, BUTTON_MAP_TOP + 320.0),
            _ => (self.anchor_x, self.anchor_y),
        }
    }
}

pub struct HitboxSpec {
    pub slot_index: usize,
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

pub fn silhouette_side_x(silhouette: DeviceSilhouette) -> f32 {
    match silhouette {
        DeviceSilhouette::SymmetricalCompact => 86.0,
        DeviceSilhouette::SymmetricalMid => 91.0,
        DeviceSilhouette::SymmetricalHump => 84.0,
        DeviceSilhouette::SymmetricalFlat => 88.0,
        DeviceSilhouette::ErgonomicRight => 83.0,
        DeviceSilhouette::ErgonomicLong => 84.0,
        DeviceSilhouette::MagnesiumDiamond => 84.0,
        DeviceSilhouette::MagnesiumLattice => 85.0,
        DeviceSilhouette::GenericMouse => 88.0,
    }
}

/// Computes a responsive scale factor so ButtonMap never clips even at `980×640`.
pub fn compute_button_map_scale(available_stage_width: f32) -> f32 {
    let usable = (available_stage_width - 32.0).max(320.0);
    (usable / BUTTON_MAP_W).clamp(0.76, 1.05)
}

pub const CALLOUTS: [CalloutSpec; 7] = [
    // Left column (1: LMB, 4: Forward, 5: Backward)
    CalloutSpec {
        slot_index: 0,
        tag: "1",
        left: 4.0,
        top: 54.0,
        width: 152.0,
        anchor_x: BUTTON_MAP_CX - 46.0,
        anchor_y: BUTTON_MAP_TOP + 54.0,
    },
    CalloutSpec {
        slot_index: 6,
        tag: "4",
        left: 4.0,
        top: 142.0,
        width: 152.0,
        anchor_x: BUTTON_MAP_CX - 86.0,
        anchor_y: BUTTON_MAP_TOP + 126.0,
    },
    CalloutSpec {
        slot_index: 7,
        tag: "5",
        left: 4.0,
        top: 200.0,
        width: 152.0,
        anchor_x: BUTTON_MAP_CX - 85.0,
        anchor_y: BUTTON_MAP_TOP + 178.0,
    },
    // Right column (2: RMB, 3: Scroll/Middle, 6: DPI+, 7: DPI-)
    CalloutSpec {
        slot_index: 1,
        tag: "2",
        left: 368.0,
        top: 44.0,
        width: 152.0,
        anchor_x: BUTTON_MAP_CX + 48.0,
        anchor_y: BUTTON_MAP_TOP + 42.0,
    },
    CalloutSpec {
        slot_index: 2,
        tag: "3",
        left: 368.0,
        top: 94.0,
        width: 152.0,
        anchor_x: BUTTON_MAP_CX + 9.0,
        anchor_y: BUTTON_MAP_TOP + 64.0,
    },
    CalloutSpec {
        slot_index: 4,
        tag: "6",
        left: 368.0,
        top: 146.0,
        width: 152.0,
        anchor_x: BUTTON_MAP_CX + 8.0,
        anchor_y: BUTTON_MAP_TOP + 126.0,
    },
    CalloutSpec {
        slot_index: 5,
        tag: "7",
        left: 368.0,
        top: 198.0,
        width: 152.0,
        anchor_x: BUTTON_MAP_CX + 8.0,
        anchor_y: BUTTON_MAP_TOP + 152.0,
    },
];

pub const BODY_HITBOXES: [HitboxSpec; 7] = [
    HitboxSpec {
        slot_index: 0,
        left: BUTTON_MAP_CX - 78.0,
        top: BUTTON_MAP_TOP + 10.0,
        width: 62.0,
        height: 128.0,
    },
    HitboxSpec {
        slot_index: 1,
        left: BUTTON_MAP_CX + 16.0,
        top: BUTTON_MAP_TOP + 10.0,
        width: 62.0,
        height: 128.0,
    },
    HitboxSpec {
        slot_index: 2,
        left: BUTTON_MAP_CX - 12.0,
        top: BUTTON_MAP_TOP + 38.0,
        width: 24.0,
        height: 54.0,
    },
    HitboxSpec {
        slot_index: 4,
        left: BUTTON_MAP_CX - 11.0,
        top: BUTTON_MAP_TOP + 114.0,
        width: 22.0,
        height: 24.0,
    },
    HitboxSpec {
        slot_index: 5,
        left: BUTTON_MAP_CX - 11.0,
        top: BUTTON_MAP_TOP + 140.0,
        width: 22.0,
        height: 24.0,
    },
    HitboxSpec {
        slot_index: 6,
        left: BUTTON_MAP_CX - 94.0,
        top: BUTTON_MAP_TOP + 102.0,
        width: 16.0,
        height: 46.0,
    },
    HitboxSpec {
        slot_index: 7,
        left: BUTTON_MAP_CX - 94.0,
        top: BUTTON_MAP_TOP + 154.0,
        width: 16.0,
        height: 48.0,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_map_scale_fits_inside_980px_minimum_window() {
        // 980 - 148 (rail) - 320 (inspector) = 512 px stage width
        let scale = compute_button_map_scale(512.0);
        assert!(BUTTON_MAP_W * scale <= 512.0 - 24.0);
        assert!(scale >= 0.76);
    }
}
