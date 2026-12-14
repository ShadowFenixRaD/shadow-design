let mut active_tab = use_signal(|| "account".to_string());

// Using Tabs wrapper (shares TabListCtx automatically)
Tabs {
    active: active_tab, // optional: omit and pass default_value for uncontrolled mode
    TabList {
        Tab {
            value: "account".to_string(),
            icon: Some(IconKind::Terminal),
            "Profile"
        }
        Tab {
            value: "security".to_string(),
            icon: Some(IconKind::Eye),
            badge: Some("2FA".to_string()),
            "Security"
        }
    }

    TabPanel { value: "account".to_string(),
        p { "User account details." }
    }
    TabPanel { value: "security".to_string(),
        p { "Two-factor authentication settings." }
    }
}
