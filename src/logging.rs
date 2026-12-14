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
//! File: logging.rs
//! Author: taylanot
//! ============================================================

use env_logger::Builder;
use log::LevelFilter;
use std::io::Write;

pub fn init(verbose: u8, quiet: bool) {
  let level = if quiet {
    LevelFilter::Error
  } else {
    match verbose {
      0 => LevelFilter::Warn,

      1 => LevelFilter::Info,

      2 => LevelFilter::Debug,

      _ => LevelFilter::Trace,
    }
  };

  Builder::new()
    .filter_level(level)
    .format(|buf, record| {
      writeln!(buf, "[{}] {}", record.level(), record.args())
    })
    .init();
}
