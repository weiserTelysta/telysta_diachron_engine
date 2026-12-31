//! Cross-platform logical window geometry persistence and monitor-safe clamping.
//!
//! Design policy:
//! - Comfortable desktop floor: `1080 × 700` logical pixels (fits MacBook Air 13"/14"/15"
//!   and 125%/150% scaled Windows laptops without clipping, while avoiding ultra-narrow compromises).
//! - Default first-launch size: up to `1440 × 900` logical pixels, clamped to `90%` of the
//!   current monitor's usable work area when the screen is smaller, and centered.
//! - Multi-monitor safety: when a saved geometry was positioned on an external monitor that is
//!   now detached, width/height are clamped to the active work area and position re-centers cleanly.

use serde::{Deserialize, Serialize};
use std::path::Path;

pub const DEFAULT_WIDTH: u32 = 1440;
pub const DEFAULT_HEIGHT: u32 = 900;
pub const MIN_WIDTH: u32 = 1080;
pub const MIN_HEIGHT: u32 = 700;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistedWindowState {
    pub width: u32,
    pub height: u32,
    #[serde(default)]
    pub x: Option<i32>,
    #[serde(default)]
    pub y: Option<i32>,
    #[serde(default)]
    pub maximized: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogicalWorkArea {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResolvedWindowBounds {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub maximized: bool,
}

pub fn compute_initial_window_bounds(
    saved: Option<&PersistedWindowState>,
    work_area: LogicalWorkArea,
) -> ResolvedWindowBounds {
    let safe_wa_w = work_area.width.max(320);
    let safe_wa_h = work_area.height.max(240);
    let floor_w = MIN_WIDTH.min(safe_wa_w);
    let floor_h = MIN_HEIGHT.min(safe_wa_h);

    let (width, height, maximized) = match saved {
        Some(s) => (
            s.width.clamp(floor_w, safe_wa_w),
            s.height.clamp(floor_h, safe_wa_h),
            s.maximized,
        ),
        None => {
            let max_launch_w = DEFAULT_WIDTH.min((safe_wa_w.saturating_mul(90)) / 100);
            let max_launch_h = DEFAULT_HEIGHT.min((safe_wa_h.saturating_mul(90)) / 100);
            (
                max_launch_w.clamp(floor_w, safe_wa_w),
                max_launch_h.clamp(floor_h, safe_wa_h),
                false,
            )
        }
    };

    let centered_x = work_area.x + ((safe_wa_w - width) / 2) as i32;
    let centered_y = work_area.y + ((safe_wa_h - height) / 2) as i32;

    let (x, y) = match saved.and_then(|s| s.x.zip(s.y)) {
        Some((sx, sy)) => {
            let wa_right = work_area.x + safe_wa_w as i32;
            let wa_bottom = work_area.y + safe_wa_h as i32;
            let win_right = sx.saturating_add(width as i32);
            let win_bottom = sy.saturating_add(height as i32);

            let overlap_w = win_right.min(wa_right) - sx.max(work_area.x);
            let overlap_h = win_bottom.min(wa_bottom) - sy.max(work_area.y);

            if overlap_w >= 120 && overlap_h >= 80 {
                let max_x = wa_right - width as i32;
                let max_y = wa_bottom - height as i32;
                (sx.clamp(work_area.x, max_x), sy.clamp(work_area.y, max_y))
            } else {
                (centered_x, centered_y)
            }
        }
        None => (centered_x, centered_y),
    };

    ResolvedWindowBounds {
        x,
        y,
        width,
        height,
        maximized,
    }
}

pub fn load_persisted_window_state(path: &Path) -> Option<PersistedWindowState> {
    let raw = std::fs::read_to_string(path).ok()?;
    let parsed: PersistedWindowState = serde_json::from_str(&raw).ok()?;
    if parsed.width == 0 || parsed.height == 0 {
        return None;
    }
    Some(parsed)
}

pub fn save_persisted_window_state(path: &Path, state: &PersistedWindowState) {
    if state.width == 0 || state.height == 0 {
        return;
    }
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(state) {
        let tmp = path.with_extension("json.tmp");
        if std::fs::write(&tmp, json).is_ok() {
            let _ = std::fs::rename(&tmp, path);
        }
    }
}

pub fn is_valid_zoom_percent(zoom_percent: u16) -> bool {
    matches!(zoom_percent, 95 | 100 | 110)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detached_4k_saved_bounds_clamp_and_recenter_on_macbook_air_13() {
        let saved = PersistedWindowState {
            width: 2200,
            height: 1300,
            x: Some(2600),
            y: Some(120),
            maximized: false,
        };
        let macbook_air_13 = LogicalWorkArea {
            x: 0,
            y: 38,
            width: 1470,
            height: 890,
        };

        let resolved = compute_initial_window_bounds(Some(&saved), macbook_air_13);
        assert_eq!(resolved.width, 1470);
        assert_eq!(resolved.height, 890);
        assert_eq!(resolved.x, 0);
        assert_eq!(resolved.y, 38);
        assert!(!resolved.maximized);
    }

    #[test]
    fn first_launch_adapts_comfortably_across_13_air_15_air_and_scaled_windows_laptops() {
        // 13.6" MacBook Air usable area (~1470 x 890): 90% => 1323 x 801, centered
        let air13 = compute_initial_window_bounds(
            None,
            LogicalWorkArea {
                x: 0,
                y: 38,
                width: 1470,
                height: 890,
            },
        );
        assert_eq!(air13.width, 1323);
        assert_eq!(air13.height, 801);
        assert!(air13.x > 0 && air13.y > 38);

        // 15.3" MacBook Air / 2K display (1710 x 1040): opens at flagship 1440 x 900 centered
        let air15 = compute_initial_window_bounds(
            None,
            LogicalWorkArea {
                x: 0,
                y: 38,
                width: 1710,
                height: 1040,
            },
        );
        assert_eq!(air15.width, 1440);
        assert_eq!(air15.height, 900);

        // Windows 1080p @ 150% DPI minus taskbar (1280 x 680): never overflows taskbar!
        let win150 = compute_initial_window_bounds(
            None,
            LogicalWorkArea {
                x: 0,
                y: 0,
                width: 1280,
                height: 680,
            },
        );
        assert!(win150.width <= 1280 && win150.width >= MIN_WIDTH);
        assert_eq!(win150.height, 680);
    }

    #[test]
    fn saved_maximized_and_corrupted_file_handling_are_safe() {
        let saved = PersistedWindowState {
            width: 1600,
            height: 980,
            x: Some(40),
            y: Some(40),
            maximized: true,
        };
        let resolved = compute_initial_window_bounds(
            Some(&saved),
            LogicalWorkArea {
                x: 0,
                y: 0,
                width: 1920,
                height: 1040,
            },
        );
        assert!(resolved.maximized);
        assert_eq!(resolved.width, 1600);
        assert_eq!(resolved.height, 980);
        assert_eq!(resolved.x, 40);
        assert_eq!(resolved.y, 40);

        let dir = std::env::temp_dir().join("telysta_win_state_test");
        std::fs::create_dir_all(&dir).unwrap();
        let corrupt = dir.join("corrupt.json");
        std::fs::write(&corrupt, "{not valid json").unwrap();
        assert!(load_persisted_window_state(&corrupt).is_none());

        let valid = dir.join("valid.json");
        save_persisted_window_state(&valid, &saved);
        assert_eq!(load_persisted_window_state(&valid), Some(saved));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
