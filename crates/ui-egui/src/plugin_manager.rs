//! Tools ▸ Plugin Manager: the list is empty until MaterialWaraq supports plugins.

use waraq_behavior::{ColumnKey, ColumnWidth};
use waraq_ui::contract::{Bind, ColumnSpec, Props as _, Show as _, ShowCollection as _, ShowContainer as _, TooltipSpec};
use waraq_ui::{buttons::Button, layout_components::Row, list::ListRow, table::Table, text::TextField};

use crate::MaterialWaraqApp;
use crate::i18n::tr;

/// Shows the plugin manager and its unsupported actions.
pub(crate) fn show(app: &mut MaterialWaraqApp, ui: &mut egui::Ui) {
    if !app.ui.windows.plugin_manager {
        return;
    }
    let columns = vec![
        ColumnSpec::new(ColumnKey::new("plugin"), tr("Plugins"), ColumnWidth::fill(1.0)),
        ColumnSpec::new(ColumnKey::new("loaded"), tr("Loaded"), ColumnWidth::Fixed(110.0)),
    ];
    let reason = tr("Plugins are not supported yet");
    let buttons = ["Refresh", "Install...", "Browse..."];
    let mut open = true;
    let dialog = waraq_ui::dialog::Dialog::new(tr("Plugin Manager")).opened(Bind::bound(&mut open));
    dialog.show(ui, |body, _| {
        TextField::search(tr("Filter"), Bind::bound(&mut app.ui.plugin_filter)).show(body);
        // The dialog body scrolls, so the list takes its content height there rather than a scroll of its own.
        Table::<usize>::new(tr("Plugins"), columns.clone())
            .natural_height(true)
            .empty(tr("No plugins are installed. MaterialWaraq does not load plugins yet."))
            .show_items(body, &waraq_behavior::keyed(&[] as &[usize], |value| *value), &mut |_, _| ListRow::new(""));
        Row::new().show(body, |row, _| {
            for label in buttons {
                Button::new(tr(label)).tooltip(TooltipSpec::new(tr(label)).disabled_text(reason)).enabled(false).show(row);
            }
        });
    });
    app.ui.windows.plugin_manager = open;
}
