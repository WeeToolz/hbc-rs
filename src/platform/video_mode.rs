//! HBC scanout geometry for the preferred Wii video modes.

pub(super) fn scanout_geometry(vi_tv_mode: u32, vi_height: u16) -> (u16, u16, u16) {
    const VI_WIDTH: u16 = 672;
    const MAX_WIDTH: u16 = 720;
    // Reborn centers the two full-height PAL scale modes in 576 lines.
    let max_height: u16 = match (vi_tv_mode, vi_height) {
        (4 | 6, 576) => 576,
        _ => 480,
    };
    (
        VI_WIDTH,
        (MAX_WIDTH - VI_WIDTH) / 2,
        max_height.saturating_sub(vi_height) / 2,
    )
}

#[cfg(test)]
mod tests {
    use super::scanout_geometry;

    #[test]
    fn preferred_modes_use_the_reborn_scanout_origin() {
        // NTSC, MPAL, and EURGB60 all use a 480-line display.
        for mode in [0, 2, 8, 10, 20, 22] {
            assert_eq!(scanout_geometry(mode, 480), (672, 24, 0));
        }
        for mode in [4, 6] {
            assert_eq!(scanout_geometry(mode, 576), (672, 24, 0));
        }
        assert_eq!(scanout_geometry(0, 448), (672, 24, 16));
    }
}
