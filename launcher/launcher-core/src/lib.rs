//! Lógica del lanzador sin interfaz: detección del entorno, validación del dump,
//! dependencias, `run.conf`, ejecución de procesos y versiones.
//!
//! Todo lo de aquí se prueba con `victory-launcher --headless`.

pub mod check;
pub mod config;
pub mod deps;
pub mod detect;
pub mod dump;
pub mod fsr;
pub mod i18n;
pub mod patches;
pub mod pipelines;
pub mod port;
pub mod prepare;
pub mod report;
pub mod runner;
pub mod settings;
pub mod updater;
pub mod version;
pub mod zrox;

pub use config::RunConf;
pub use detect::{Check, Report, Status};
pub use dump::Dump;
