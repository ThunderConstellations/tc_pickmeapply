pub mod gui;
pub mod state;
pub mod features;
pub mod tracking;
pub mod onboarding;

use eframe::egui;
use state::AppState;
use gui::render_gui;

pub struct TC_PickMeApply {
    state: AppState,
}

impl TC_PickMeApply {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Initialize application state
        let state = AppState::new(cc);
        
        Self { state }
    }
}

impl eframe::App for TC_PickMeApply {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        render_gui(ctx, &mut self.state);
    }
}
