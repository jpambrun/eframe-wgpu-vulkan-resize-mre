use eframe::{egui, App, CreationContext, Frame, NativeOptions};

fn main() -> eframe::Result<()> {
    let native_options = NativeOptions::default();
    eframe::run_native(
        "Empty Window",
        native_options,
        Box::new(|cc| Ok(Box::new(EmptyApp::new(cc)))),
    )
}

struct EmptyApp;

impl EmptyApp {
    fn new(_cc: &CreationContext<'_>) -> Self {
        Self
    }
}

impl App for EmptyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut Frame) {
        egui::CentralPanel::default().show(ctx, |_ui| {});
    }
}