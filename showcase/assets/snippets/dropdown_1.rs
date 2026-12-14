let mut is_open = use_signal(|| false);
let mut is_top_open = use_signal(|| false);

// Standard downward opening
Dropdown {
    is_open: is_open,
    placement: DropdownPlacement::BottomRight,
    trigger: rsx! {
        Button {
            variant: ButtonVariant::Primary,
            right_icon: rsx! { ChevronDownIcon { size: 14 } },
            "Actions Menu"
        }
    },
    DropdownItem {
        icon: Some(IconKind::Terminal),
        onclick: move |_| { is_open.set(false); },
        "Terminal Console"
    }
}

// Open upward (when near bottom of card)
Dropdown {
    is_open: is_top_open,
    placement: DropdownPlacement::TopRight,
    trigger: rsx! {
        Button {
            variant: ButtonVariant::Secondary,
            right_icon: rsx! { ChevronUpIcon { size: 14 } },
            "Top Menu"
        }
    },
    DropdownItem {
        onclick: move |_| { is_top_open.set(false); },
        "Action..."
    }
}
