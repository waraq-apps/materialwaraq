use crate::i18n::tr;
use waraq_ui::contract::{Props as _, Show as _, ShowContainer as _};
use egui::Ui;
use materialwaraq_engine::{
    FunctionGraphTarget,
    core::{FunctionGraph, Graph},
};

pub(super) fn show(ui: &mut Ui, document: &Graph, target: &FunctionGraphTarget, graph: &FunctionGraph) {
    let messages = materialwaraq_engine::function_inspection::warnings_for(document, target, graph);
    let expected = materialwaraq_engine::function_output::expected_type(document, target);
    if messages.is_empty() && expected.is_none() {
        return;
    }
    let tip = tr("Choose an output of the expected type and connect it to a value source, such as a constant or variable input");
    let _ = waraq_ui::layout_components::Stack::new().show(ui, |ui, _| {
        if let Some(expected) = &expected {
            let _ = waraq_ui::display::Text::new(format!("{}: {}", tr("Expected output"), expected.label())).shade(waraq_ui::display::Shade::Muted).show(ui);
        }
        for message in &messages {
            let _ = waraq_ui::notices::Notice::new(waraq_theme::variant::Tone::Warn, message.clone()).tooltip(tip).show(ui);
        }
    });
}
