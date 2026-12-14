ContextMenu {
    ContextMenuTrigger {
        div { class: "p-12 border border-dashed rounded-xl text-center",
            "Fai click destro qui dentro"
        }
    }
    ContextMenuContent {
        ContextMenuItem {
            label: "Copia".to_string(),
            icon: Some(IconKind::Copy),
            shortcut: Some("Ctrl+C".to_string()),
            onclick: move |_| println!("Copia"),
        }
        ContextMenuItem {
            label: "Taglia".to_string(),
            shortcut: Some("Ctrl+X".to_string()),
        }
        ContextMenuSeparator {}
        ContextMenuCheckboxItem {
            label: "Mostra griglia".to_string(),
            checked: show_grid(),
            onchange: move |val| show_grid.set(val),
        }
        ContextMenuSeparator {}
        ContextMenuItem {
            label: "Elimina".to_string(),
            icon: Some(IconKind::Trash2),
            danger: true,
            shortcut: Some("Del".to_string()),
        }
    }
}
