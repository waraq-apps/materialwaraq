use crate::{MaterialWaraqApp, graph::node_selection, i18n::tr};
use waraq_ui::contract::{Props as _, Show as _};
use egui::Ui;
use materialwaraq_engine::{
    core::{FunctionGraph, Value},
    nodes::function::node_label,
};

fn current(app: &MaterialWaraqApp) -> Option<(&FunctionGraph, u32)> {
    let editor = app.function_editor.as_ref()?;
    let graph = editor.current(app)?;
    let id = node_selection::inspected(&editor.selection, editor.inspected_node)?;
    graph.node(id)?;
    Some((graph, id))
}

pub(crate) fn title(app: &MaterialWaraqApp) -> Option<String> {
    let (graph, id) = current(app)?;
    let label = node_label(graph.node(id)?);
    Some(format!("{label} - {}", tr("Properties")))
}

pub(crate) fn show(app: &mut MaterialWaraqApp, ui: &mut Ui) -> bool {
    let Some((graph, id)) = current(app) else { return false };
    let Some(node) = graph.node(id) else { return false };
    let op = node.op.clone();
    let value = node.value.clone();
    let instance = node.instance.clone();
    let source = node.source.clone();
    let missing = node.missing.is_some();
    let output = materialwaraq_engine::nodes::function::output_node(graph).is_some_and(|n| n.id == id);
    let target = app.function_editor.as_ref().and_then(|e| e.command_target());
    let Some(target) = target else { return false };
    // The material panel's container, so every graph type's Properties keep one inset; the dock tab names the node.
    let salt = (app.session.graph, "function-node", id);
    crate::properties::inspect(app, ui, salt, |app, ui| {
        if output {
            let _ = waraq_ui::display::Text::new(tr("Output node")).show(ui);
        }
        if let Some(instance) = &instance {
            let package = if instance.package.is_empty() { tr("This package") } else { tr(&instance.package) };
            let _ = waraq_ui::display::Text::new(format!("{}: {package}", tr("Source"))).show(ui);
            let _ = waraq_ui::display::Text::new(tr(&instance.graph).to_owned()).show(ui);
            if let Some(Err(error)) = &source {
                let _ = waraq_ui::display::Text::new(error.clone()).tone(waraq_theme::variant::Tone::Bad).show(ui);
            }
        }
        if missing {
            let _ = waraq_ui::display::Text::new(tr("Missing function operation")).tone(waraq_theme::variant::Tone::Bad).show(ui);
            return;
        }
        let Some(value) = &value else { return };
        let getter = (op.starts_with("get_") || op == "isdefined") && matches!(value, Value::Text(_));
        // Each value has its caption over its control, as the material panel's parameters do; a check box names itself.
        if !matches!(value, Value::Bool(_)) {
            crate::properties::caption::caption(ui, if getter { tr("Variable name") } else { tr("Value") }, false);
        }
        let events = if getter && let Value::Text(name) = value {
            let entries: Vec<_> = target
                .variables(&app.session, id)
                .ok()
                .unwrap_or_default()
                .into_iter()
                .map(|v| waraq_ui::contract::Entry::new(v.name.clone(), v.name))
                .collect();
            let mut shown = name.clone();
            let output = waraq_ui::pickers::ComboBox::new(tr("Variable name"), waraq_ui::contract::Bind::bound(&mut shown), &entries)
                .placeholder(tr("Variable name"))
                .sizing(waraq_ui::contract::Sizing::FillWidth)
                .show(ui);
            output.edit.events.map(Value::Text)
        } else {
            crate::value_editor::show(ui, value)
        };
        let _ = crate::edit_commit::send(
            app,
            &events,
            "graph.function.edit",
            |value| serde_json::json!({"target":target, "edit":{"action":"value", "id":id, "value":value}, "merge":true}),
        );
    });
    true
}

#[cfg(test)]
mod tests {
    use crate::{MaterialWaraqApp, UiState};
    use egui::accesskit::Role;
    use egui_kittest::Harness;
    use egui_kittest::kittest::{By, NodeT as _, Queryable};
    use materialwaraq_engine::core::{FunctionGraph, Value};
    use serde_json::json;

    /// Guards the function node panel (review on #347): a constant's value has its caption above it, and a vector's
    /// components carry their letters and share one line inside the panel.
    #[test]
    fn a_vector_constant_shows_its_caption_and_its_named_components_on_one_line() {
        let mut app = MaterialWaraqApp::headless(materialwaraq_engine::new_session(), UiState::default());
        app.run("file.new", json!({"kind": "function"})).unwrap();
        let mut graph = FunctionGraph::default();
        let id = graph.add_constant(Value::Int3([1, 2, 3]));
        app.run("graph.function.set", json!({"function": graph})).unwrap();
        let mut editor = crate::function::FunctionEditor::standalone(app.session.graph);
        editor.selection = vec![id];
        app.function_editor = Some(editor);
        let mut harness = Harness::builder()
            .with_size(egui::vec2(320.0, 600.0))
            .with_context_setup(|ctx| {
                MaterialWaraqApp::install_headless_runtime(ctx, None).expect("runtime");
            })
            .build_ui_state(
                |ui, app: &mut MaterialWaraqApp| {
                    super::show(app, ui);
                },
                app,
            );
        harness.run();

        let caption = harness.get_all(By::new().label("Value")).find(|node| node.accesskit_node().role() == Role::Label).expect("a Value caption").rect();
        let components: Vec<_> =
            ["X", "Y", "Z"].iter().map(|axis| harness.get_all(By::new().role(Role::SpinButton).label(axis)).next().expect("component").rect()).collect();
        assert!(components.iter().all(|rect| caption.bottom() <= rect.top() + 0.5), "the caption {caption:?} sits above {components:?}");
        assert!(components.iter().all(|rect| (rect.top() - components[0].top()).abs() < 2.0), "one line: {components:?}");
        assert!(components.iter().all(|rect| rect.right() <= 320.0), "inside the panel: {components:?}");
    }
}
