// Copyright 2026 The Grim Developers
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use crate::gui::Colors;
use crate::gui::icons::FILE_X;
use crate::gui::platform::PlatformCallbacks;
use crate::gui::views::View;
use crate::{AppConfig, Settings};
use std::fs;

pub struct LoggingSettingsContent {}

impl Default for LoggingSettingsContent {
	fn default() -> Self {
		Self {}
	}
}

impl LoggingSettingsContent {
	pub fn ui(&self, ui: &mut egui::Ui, cb: &dyn PlatformCallbacks) {
		let debug_logging = AppConfig::debug_logging();
		View::checkbox(ui, debug_logging, t!("app_settings.debug"), || {
			AppConfig::toggle_debug_logging();
		});
		ui.add_space(8.0);
		// Draw button to share log file.
		let text = format!("{} {}", FILE_X, t!("share"));
		View::colored_text_button(
			ui,
			text,
			Colors::blue(),
			Colors::white_or_black(false),
			|| {
				if let Ok(data) = fs::read_to_string(Settings::log_path()) {
					let name = Settings::LOG_FILE_NAME.to_string();
					let _ = cb.share_data(name, data.as_bytes().to_vec());
				}
			},
		);
	}
}
