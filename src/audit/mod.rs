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
//! File: mod.rs
//! Author: taylanot
//! ============================================================
pub mod models;
mod python;
mod r;
use crate::container::traits::ContainerEngine;
use models::AuditReport;
pub fn run<C: ContainerEngine + ?Sized>(
  engine: &C,
  image: &str,
) -> Result<AuditReport, String> {
  let mut report = AuditReport {
    python_packages: python::audit(engine, image)?,
    r_packages: r::audit(engine, image)?,
    description: None,
  };

  report.sort_packages();

  Ok(report)
}
#[cfg(test)]
pub(crate) mod test_utils;
