//! GPU selection for the egui window.
//!
//! egui-wgpu asks for `PowerPreference::HighPerformance` by default. On a hybrid laptop
//! (Intel iGPU + NVIDIA dGPU under X11 PRIME) that puts the window on the NVIDIA GPU
//! while the X screen is driven by the iGPU, and every frame then crosses the PRIME
//! link back to the outputs the NVIDIA card drives. With the proprietary driver this
//! stalls those outputs: the second monitor freezes while Phone-TV is open.
//!
//! A control panel needs no discrete GPU, so the integrated one is asked for instead.
//! `WGPU_POWER_PREF` (`low` / `high` / `none`) still wins, for anyone who wants the old
//! behaviour back.

use eframe::egui_wgpu::{WgpuConfiguration, WgpuSetup};
use eframe::wgpu::PowerPreference;

/// The power preference to use: the `WGPU_POWER_PREF` override if any, else low power.
pub fn power_preference(env_override: Option<PowerPreference>) -> PowerPreference {
    env_override.unwrap_or(PowerPreference::LowPower)
}

/// wgpu options that keep rendering on the integrated GPU.
pub fn wgpu_options() -> WgpuConfiguration {
    let mut config = WgpuConfiguration::default();
    if let WgpuSetup::CreateNew(setup) = &mut config.wgpu_setup {
        setup.power_preference = power_preference(PowerPreference::from_env());
    }
    config
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_the_integrated_gpu() {
        // HighPerformance (egui-wgpu's default) froze PRIME-driven monitors.
        assert_eq!(power_preference(None), PowerPreference::LowPower);
    }

    #[test]
    fn env_override_still_wins() {
        assert_eq!(
            power_preference(Some(PowerPreference::HighPerformance)),
            PowerPreference::HighPerformance
        );
    }

    #[test]
    fn wgpu_options_request_low_power_without_override() {
        if PowerPreference::from_env().is_some() {
            return; // the developer's own override is honoured; nothing to check
        }
        match wgpu_options().wgpu_setup {
            WgpuSetup::CreateNew(setup) => {
                assert_eq!(setup.power_preference, PowerPreference::LowPower)
            }
            WgpuSetup::Existing(_) => panic!("expected a fresh wgpu setup"),
        }
    }
}
