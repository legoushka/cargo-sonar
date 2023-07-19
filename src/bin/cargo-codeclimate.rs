#![deny(clippy::all, clippy::cargo)]
// Clippy restrictions
#![warn(
    clippy::pedantic,
    clippy::as_conversions,
    clippy::create_dir,
    clippy::dbg_macro,
    clippy::decimal_literal_representation,
    clippy::exhaustive_enums,
    clippy::expect_used,
    clippy::filetype_is_file,
    clippy::float_cmp_const,
    clippy::get_unwrap,
    clippy::if_then_some_else_none,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::integer_division,
    clippy::let_underscore_must_use,
    clippy::lossy_float_literal,
    clippy::map_err_ignore,
    clippy::mem_forget,
    clippy::missing_inline_in_public_items,
    clippy::mod_module_files,
    clippy::multiple_inherent_impl,
    clippy::panic,
    clippy::panic_in_result_fn,
    clippy::pattern_type_mismatch,
    clippy::rest_pat_in_fully_bound_structs,
    clippy::same_name_method,
    clippy::unseparated_literal_suffix,
    clippy::str_to_string,
    clippy::string_add,
    clippy::string_to_string,
    clippy::todo,
    clippy::unimplemented,
    clippy::unnecessary_self_imports,
    clippy::unneeded_field_pattern,
    clippy::unwrap_in_result,
    clippy::unwrap_used,
    clippy::use_debug,
    clippy::verbose_file_reads
)]
#![doc = include_str!("../../README.md")]

#[cfg(any(
    feature = "audit",
    feature = "clippy",
    feature = "deny",
    feature = "outdated",
    feature = "udeps",
))]
use clap::Parser as _;
use eyre::{Context as _, Result};
use tracing::Level;
use tracing_subscriber::{prelude::*, EnvFilter};

fn init_tracer() {
    let default_level = Level::INFO;
    let rust_log =
        std::env::var(EnvFilter::DEFAULT_ENV).unwrap_or_else(|_| default_level.to_string());
    let env_filter_subscriber = EnvFilter::try_new(rust_log).unwrap_or_else(|e| {
        eprintln!(
            "invalid {}, falling back to level '{}' - {}",
            EnvFilter::DEFAULT_ENV,
            default_level,
            e,
        );
        EnvFilter::new(default_level.to_string())
    });
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(env_filter_subscriber)
        .init();
}

fn main() -> Result<()> {
    init_tracer();
    color_eyre::install()?;
    // When calling `cargo sonar` binary, the first 2 arguments are
    // - `cargo-sonar`
    // - `sonar`
    // which is different from calling the binary directly.
    // If `sonar` is the second argument, we filter it out.
    let options = cargo_sonar::Command::parse_from(
        std::env::args_os()
            .enumerate()
            .filter(|&(i, ref args)| !(i == 1 && args == "sonar"))
            .map(|(_, args)| args),
    );

    let options = &options;
    let converter = cargo_sonar::Converter::try_new()?;
    let codeclimate = converter.codeclimatize(options)?;
    let file = std::fs::File::create(&options.codeclimate_path)
        .with_context(|| format!("failed to create '{:?}' file", &options.codeclimate_path))?;
    tracing::info!("{} codeclimate issues created", codeclimate.len());
    #[cfg(not(debug_assertions))]
    let writer = serde_json::to_writer;
    #[cfg(debug_assertions)]
    let writer = serde_json::to_writer_pretty;
    writer(file, &codeclimate).context(format!(
        "failed to write sonar issues to '{:?}' file",
        &options.codeclimate_path,
    ))?;

    Ok(())
}
