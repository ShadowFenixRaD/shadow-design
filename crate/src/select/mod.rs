//! Selection components: `Select`, `MultiSelect`, `Combobox`, and `SelectItem`.

pub(crate) mod combobox;
pub(crate) mod logic;
pub(crate) mod multi;
pub(crate) mod shared;
pub(crate) mod single;
pub(crate) mod types;

pub use combobox::*;
pub use logic::{display_label, filter_items};
pub use multi::*;
pub use single::*;
pub use types::*;

#[cfg(test)]
mod tests {
    use super::logic::{next_active_index, prev_active_index, toggle_multi_value};
    use super::*;

    #[test]
    fn test_select_menu_class_emits_glow_modifier() {
        assert_eq!(
            super::logic::select_menu_class("animate-dropdown-enter", "rounded-md", true),
            "sd-select-menu animate-dropdown-enter rounded-md sd-select-menu--glow"
        );
        assert_eq!(
            super::logic::select_menu_class("animate-dropdown-enter", "", false),
            "sd-select-menu animate-dropdown-enter"
        );
    }

    #[test]
    fn test_select_item_builders() {
        let item = SelectItem::new("val1", "Label 1")
            .with_description("Desc 1")
            .with_group("Group A");

        assert_eq!(item.value, "val1");
        assert_eq!(item.label, "Label 1");
        assert_eq!(item.description.as_deref(), Some("Desc 1"));
        assert_eq!(item.group.as_deref(), Some("Group A"));
        assert!(!item.disabled);

        let disabled_item = item.disabled();
        assert!(disabled_item.disabled);
    }

    #[test]
    fn test_select_item_conversions() {
        let item1: SelectItem = "option_1".into();
        assert_eq!(item1.value, "option_1");
        assert_eq!(item1.label, "option_1");

        let item2: SelectItem = ("key", "Display").into();
        assert_eq!(item2.value, "key");
        assert_eq!(item2.label, "Display");
    }

    #[test]
    fn test_display_label() {
        let data = vec![
            SelectItem::new("val1", "Label 1"),
            SelectItem::new("val2", "Label 2"),
        ];

        let (lbl, is_placeholder) = display_label(&data, Some("val1"), "Select an option...");
        assert_eq!(lbl, "Label 1");
        assert!(!is_placeholder);

        let (lbl, is_placeholder) =
            display_label(&data, Some("custom_val"), "Select an option...");
        assert_eq!(lbl, "custom_val");
        assert!(!is_placeholder);

        let (lbl, is_placeholder) = display_label(&data, None, "Select an option...");
        assert_eq!(lbl, "Select an option...");
        assert!(is_placeholder);
    }

    #[test]
    fn test_filter_items() {
        let data = vec![
            SelectItem::new("apple", "Apple").with_description("Fruit"),
            SelectItem::new("banana", "Banana").with_description("Yellow fruit"),
            SelectItem::new("carrot", "Carrot").with_description("Vegetable"),
        ];

        let all = filter_items(&data, "");
        assert_eq!(all.len(), 3);

        let fruit = filter_items(&data, "fruit");
        assert_eq!(fruit.len(), 2);
        assert_eq!(fruit[0].value, "apple");
        assert_eq!(fruit[1].value, "banana");

        let ban = filter_items(&data, "BAN");
        assert_eq!(ban.len(), 1);
        assert_eq!(ban[0].value, "banana");

        let none = filter_items(&data, "xyz");
        assert_eq!(none.len(), 0);
    }

    #[test]
    fn test_keyboard_navigation_and_toggle() {
        let enabled = [0, 2, 3];
        assert_eq!(next_active_index(&enabled, None, 4, false), Some(0));
        assert_eq!(next_active_index(&enabled, Some(0), 4, false), Some(2));
        assert_eq!(next_active_index(&enabled, Some(3), 4, true), Some(4));
        assert_eq!(prev_active_index(&enabled, None, 4, false), Some(3));
        // ArrowUp from the first enabled option wraps to the last one
        // (symmetric wrap per issue #116) — no "create row" fallback.
        assert_eq!(prev_active_index(&enabled, Some(0), 4, true), Some(3));
        assert_eq!(
            toggle_multi_value(&["a".to_string(), "b".to_string()], "a"),
            vec!["b".to_string()]
        );
        assert_eq!(
            toggle_multi_value(&["b".to_string()], "a"),
            vec!["b".to_string(), "a".to_string()]
        );
    }
}
