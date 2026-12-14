Menubar {
    border: true,
    MenubarMenu {
        id: Some("file".to_string()),
        MenubarTrigger { "File" }
        MenubarContent {
            MenubarItem {
                label: Some("New File".to_string()),
                shortcut: Some("Ctrl+N".to_string()),
                icon: Some(SvgIcon::from(IconKind::Code)),
                on_click: move |_| println!("New file!"),
            }
            MenubarItem {
                label: Some("Save".to_string()),
                shortcut: Some("Ctrl+S".to_string()),
                on_click: move |_| println!("Save!"),
            }
            MenubarSeparator {}
            MenubarItem {
                label: Some("Exit".to_string()),
                shortcut: Some("Alt+F4".to_string()),
            }
        }
    }
    MenubarMenu {
        id: Some("view".to_string()),
        MenubarTrigger { "View" }
        MenubarContent {
            MenubarItem {
                label: Some("Terminal".to_string()),
                checked: Some(true),
                shortcut: Some("Ctrl+`".to_string()),
            }
        }
    }
}
