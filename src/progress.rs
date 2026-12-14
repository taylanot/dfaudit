// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 taylanot
//
// This file is part of dfaudit.
//
// dfaudit is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// dfaudit is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with dfaudit.  If not, see <https://www.gnu.org/licenses/>.

//! ============================================================
//! File: progress.rs
//! Author: taylanot
//! ============================================================

use indicatif::{ProgressBar, ProgressStyle};
use std::time::Duration;

pub struct Spinner {
  bar: Option<ProgressBar>,
}

impl Spinner {
  pub fn new(verbose: u8, message: &str) -> Self {
    if verbose > 1 {
      return Spinner {
        bar: None,
      };
    }

    let bar = ProgressBar::new_spinner();

    bar.set_style(ProgressStyle::with_template("{spinner} {msg}").unwrap());

    bar.set_message(message.to_string());

    bar.enable_steady_tick(Duration::from_millis(100));

    Spinner {
      bar: Some(bar),
    }
  }

  pub fn finish(self) {
    if let Some(bar) = self.bar {
      bar.finish_and_clear();
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spinner_in_debug_mode() {
    let spinner = Spinner::new(2, "testing");

    assert!(spinner.bar.is_none());
  }

  #[test]
  fn spinner_in_normal_mode() {
    let spinner = Spinner::new(0, "testing");

    assert!(spinner.bar.is_some());
  }

  #[test]
  fn spinner_with_info_logging() {
    let spinner = Spinner::new(1, "testing");

    assert!(spinner.bar.is_some());
  }

  #[test]
  fn without_spinner() {
    let spinner = Spinner::new(2, "testing");

    spinner.finish();
  }

  #[test]
  fn with_spinner() {
    let spinner = Spinner::new(0, "testing");

    spinner.finish();
  }
}
