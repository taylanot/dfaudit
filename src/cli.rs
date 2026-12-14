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
//! File: cli.rs
//! Author: taylanot
//! ============================================================

use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Default)]
#[command(version)]
pub struct Cli {
  #[arg(short = 'f', long = "file")]
  pub file: Option<PathBuf>,

  #[arg(short = 'p', long = "path")]
  pub path: Option<PathBuf>,

  #[arg(short, long, default_value = "audit")]
  pub output: PathBuf,

  #[arg(short, long, default_value = "docker")]
  pub engine: String,

  /// Increase logging verbosity
  #[arg( short, long, action = clap::ArgAction::Count)]
  pub verbose: u8,

  #[arg(short, long)]
  pub quiet: bool,

  #[arg(long)]
  pub build: bool,

  #[arg(long)]
  pub html: bool,

  #[arg(long)]
  pub prune: bool,

  #[arg(short, long, default_value = "temp-image")]
  pub image_name: String,
}

/// I believe this to be unnecessary but oke!
#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn default_values() {
    let cli = Cli::parse_from(["dfaudit"]);

    assert_eq!(cli.output, PathBuf::from("audit"));
    assert_eq!(cli.image_name, "temp-image");
    assert_eq!(cli.verbose, 0);
    assert!(!cli.quiet);
    assert!(cli.file.is_none());
    assert!(cli.path.is_none());
  }

  #[test]
  fn file_argument() {
    let cli = Cli::parse_from(["dfaudit", "--file", "Dockerfile"]);

    assert_eq!(cli.file, Some(PathBuf::from("Dockerfile")));
  }

  #[test]
  fn path_argument() {
    let cli = Cli::parse_from(["dfaudit", "--path", "/tmp/project"]);

    assert_eq!(cli.path, Some(PathBuf::from("/tmp/project")));
  }

  #[test]
  fn custom_output_and_image() {
    let cli = Cli::parse_from([
      "dfaudit",
      "--output",
      "reports",
      "--image-name",
      "my-image",
    ]);

    assert_eq!(cli.output, PathBuf::from("reports"));

    assert_eq!(cli.image_name, "my-image");
  }

  #[test]
  fn verbose_flag() {
    let cli = Cli::parse_from(["dfaudit", "-vvv"]);

    assert_eq!(cli.verbose, 3);
  }

  #[test]
  fn quiet_flag() {
    let cli = Cli::parse_from(["dfaudit", "--quiet"]);

    assert!(cli.quiet);
  }
}
