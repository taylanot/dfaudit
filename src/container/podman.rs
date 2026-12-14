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
//! File: podman.rs
//! Author: taylanot
//! ============================================================

use std::{
  env, io,
  path::Path,
  process::{Command, Stdio},
};

use log::{debug, info};

use super::traits::ContainerEngine;

pub struct Podman {
  verbose: u8,
}

impl Podman {
  pub fn new(verbose: u8) -> Self {
    Podman {
      verbose,
    }
  }

  fn ready(&self) -> Result<(), String> {
    info!("Checking Podman installation");

    let mut command = Command::new("podman");

    command.arg("info");

    if self.verbose <= 1 {
      command.stdout(Stdio::null()).stderr(Stdio::null());
    }

    let status = command.status().map_err(|e| {
      if e.kind() == io::ErrorKind::NotFound {
        "Podman is not installed or not found on PATH.".to_string()
      } else {
        format!("Failed to run docker: {}", e)
      }
    })?;

    if !status.success() {
      return Err("Podman is not installed or is unavailable.".into());
    }

    self.start_machine()?;

    Ok(())
  }

  fn start_machine(&self) -> Result<(), String> {
    let os = env::consts::OS;

    // Linux does not use Podman Machine.
    if os != "macos" && os != "windows" {
      debug!("Podman Machine not required on {}", os);

      return Ok(());
    }

    info!("Checking Podman machine status");

    let output = Command::new("podman")
      .args(["machine", "info"])
      .output()
      .map_err(|e| e.to_string())?;

    if !output.status.success() {
      return Err("Failed to query Podman machine.".into());
    }

    let machine_info = String::from_utf8_lossy(&output.stdout);

    let running =
      machine_info.lines().any(|line| line.trim() == "machinestate: Running");

    if running {
      info!("Podman machine is already running");

      return Ok(());
    }

    info!("Starting Podman machine");

    let mut command = Command::new("podman");

    command.args(["machine", "start"]);

    if self.verbose <= 1 {
      command.stdout(Stdio::null()).stderr(Stdio::null());
    }

    let status = command.status().map_err(|e| e.to_string())?;

    if status.success() {
      info!("Podman machine started");

      Ok(())
    } else {
      Err("Failed to start Podman machine.".into())
    }
  }
}

impl ContainerEngine for Podman {
  fn build(&self, file: &Path) -> Result<(), String> {
    self.ready()?;

    info!("Building image from '{}'", file.display());

    let mut command = Command::new("podman");

    command
      .args(["build", "-t", "temp-image", "--format", "docker"])
      .arg("-f")
      .arg(file);

    if self.verbose <= 1 {
      command.stdout(Stdio::null()).stderr(Stdio::null());
    }

    let status = command.status().map_err(|e| e.to_string())?;

    if status.success() {
      info!("Build completed successfully");

      Ok(())
    } else {
      Err("Podman build failed.".into())
    }
  }

  fn run(&self, image: &str, command: &[&str]) -> Result<Vec<u8>, String> {
    self.ready()?;

    debug!("Running '{}' with {:?}", image, command);

    let output = Command::new("podman")
      .arg("run")
      .arg("--rm")
      .arg(image)
      .args(command)
      .output()
      .map_err(|e| e.to_string())?;

    if output.status.success() {
      Ok(output.stdout)
    } else {
      Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
  }

  fn remove(&self, image: &str) -> Result<(), String> {
    info!("Removing temporary image '{}'...", image);

    let mut command = Command::new("podman");

    command.args(["rmi", image, "--force"]);

    if self.verbose <= 1 {
      command.stdout(Stdio::null()).stderr(Stdio::null());
    }

    let status = command.status().map_err(|e| e.to_string())?;

    if status.success() {
      info!("Temporary image removed.");

      Ok(())
    } else {
      Err("Failed to remove temporary image.".into())
    }
  }

  fn clean(&self) -> Result<(), String> {
    info!("Pruning the cache");

    let mut command = Command::new("podman");

    command.args(["system", "prune", "-af"]);

    if self.verbose <= 1 {
      command.stdout(Stdio::null()).stderr(Stdio::null());
    }

    let status = command.status().map_err(|e| e.to_string())?;

    if status.success() {
      info!("Pruned!");
      Ok(())
    } else {
      Err(format!("podman system prune failed with status: {status}"))
    }
  }
}
