mod app;
mod logic;
mod types;
mod ui;

use app::SoapApp;
use eframe::egui;

fn main() -> Result<(), eframe::Error> {
    env_logger::init();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([800.0, 600.0]),
        ..Default::default()
    };
    let app_title = format!(
        "soapui-rs {} w/ bsoap {}",
        env!("CARGO_PKG_VERSION"),
        bsoap::BSOAP_VER
    );
    eframe::run_native(
        &app_title,
        options,
        Box::new(|_cc| Ok(Box::new(SoapApp::new()))),
    )
}
