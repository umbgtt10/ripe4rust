// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::adapters::cargo::cargo_command::CargoCommand;
use crate::adapters::cargo::metadata_failure::MetadataFailure;
use crate::adapters::cargo::metadata_reader::MetadataReader;
use crate::system::traits::command_runner::CommandRunner;
use ripe4rust_core::inputs::port_failure::PortFailure;
use ripe4rust_core::inputs::workspace::Workspace;
use ripe4rust_core::traits::workspace_metadata::WorkspaceMetadata;
use std::path::PathBuf;

/// `cargo metadata --format-version 1 --locked --all-features`: the members and
/// the lock, and with `--filter-platform` which crates a target's build resolves.
/// `--locked` keeps the lock file as it is -- one it would have to write is
/// `lock-outdated` --, and `--offline` the network out of an offline plan.
/// `--all-features` reads the graph cargo resolves the lock with, every feature
/// of every member on: under the default features alone a crate only a feature
/// reaches was missing from the plan, and once the lock first moved `check`
/// counted it as joining a lock it had always been in.
pub struct CargoMetadata<'a> {
    runner: &'a dyn CommandRunner,
    dir: PathBuf,
    offline: bool,
}

impl<'a> CargoMetadata<'a> {
    pub fn new(runner: &'a dyn CommandRunner, dir: PathBuf, offline: bool) -> Self {
        Self {
            runner,
            dir,
            offline,
        }
    }

    fn metadata(&self, filter: &[&str]) -> Result<String, PortFailure> {
        let mut args = [
            "metadata",
            "--format-version",
            "1",
            "--locked",
            "--all-features",
        ]
        .map(String::from)
        .to_vec();
        if self.offline {
            args.push(String::from("--offline"));
        }
        args.extend(filter.iter().map(|word| String::from(*word)));
        let output = CargoCommand::new(self.runner, self.dir.clone())
            .run(args, |detail| MetadataFailure.of(detail))?;
        Ok(output.stdout)
    }
}

impl WorkspaceMetadata for CargoMetadata<'_> {
    fn read(&self) -> Result<Workspace, PortFailure> {
        MetadataReader.workspace(&self.metadata(&[])?)
    }

    fn reached_by(&self, target: &str) -> Result<Vec<String>, PortFailure> {
        MetadataReader.registry_crates(&self.metadata(&["--filter-platform", target])?)
    }
}
