//! `wikicraft`: Standalone binary entrypoint for WikiCraft Studio.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use craft_biz_ui::{bookend, shell};
use eframe::egui;
use wikicraft_app::WikiCraftApp;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--smoke") {
        if let Err(e) = bookend::smoke("WikiCraft", env!("CARGO_PKG_VERSION"), "wiki") {
            eprintln!("smoke: menu: {e}");
            std::process::exit(1);
        }
        println!("smoke: ok (wikicraft)");
        return Ok(());
    }

    let app = match WikiCraftApp::open_default() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1160.0, 740.0])
            .with_min_inner_size([800.0, 500.0])
            .with_title("WikiCraft Studio"),
        ..Default::default()
    };

    eframe::run_native(
        "WikiCraft",
        native_options,
        Box::new(move |cc| {
            shell::install(&cc.egui_ctx, app.settings());
            Ok(Box::new(app))
        }),
    )
}
