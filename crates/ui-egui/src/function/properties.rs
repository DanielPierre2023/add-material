use add_material_engine::{core::FunctionGraph, nodes::function::node_label};
use egui::Ui;

use crate::{AddMaterialApp, graph::node_selection, i18n::tr};

fn current(app: &AddMaterialApp) -> Option<(&FunctionGraph, u32)> {
    let editor = app.function_editor.as_ref()?;
    let graph = editor.current(app)?;
    let id = node_selection::inspected(&editor.selection, editor.inspected_node)?;
    graph.node(id)?;
    Some((graph, id))
}

pub(crate) fn title(app: &AddMaterialApp) -> Option<String> {
    let (graph, id) = current(app)?;
    let node = graph.node(id)?;
    let label = node_label(node);
    Some(format!("{label} - {}", tr("Properties")))
}

pub(crate) fn show(app: &mut AddMaterialApp, ui: &mut Ui) -> bool {
    let Some((graph, id)) = current(app) else { return false };

    let Some(node) = graph.node(id) else { return false };

    let label = node_label(node);
    ui.heading(tr(label));
    if add_material_engine::nodes::function::output_node(graph).is_some_and(|node| node.id == id) {
        ui.label(tr("Output node"));
    }

    if let Some(instance) = &node.instance {
        ui.label(format!("Source: {}", if instance.package.is_empty() { "This package" } else { &instance.package }));
        ui.label(&instance.graph);
        if let Some(Err(error)) = &node.source {
            ui.colored_label(egui::Color32::from_rgb(255, 90, 180), error);
        }
    }
    if node.missing.is_some() {
        ui.colored_label(egui::Color32::from_rgb(255, 90, 180), tr("Missing function operation"));
        return true;
    }

    let mut value = node.value.clone();
    let changed = if (node.op.starts_with("get_") || node.op == "isdefined")
        && let Some(add_material_engine::core::Value::Text(name)) = &mut value
    {
        let variables = app
            .function_editor
            .as_ref()
            .and_then(|editor| editor.command_target())
            .and_then(|target| target.variables(&app.session, id).ok())
            .unwrap_or_default();
        super::variable_picker::show(ui, id, name, &variables)
    } else {
        value.as_mut().is_some_and(|value| crate::value_editor::show(ui, value))
    };
    if changed
        && let Some(value) = value
        && let Some(mut editor) = app.function_editor.take()
    {
        editor.edit(app, add_material_engine::FunctionEdit::Value { id, value }, true);
        app.function_editor = Some(editor);
    }

    true
}
