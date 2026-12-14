let mut date = use_signal(|| Some(Date::new(2026, 10, 22)));

// Single Date
DatePicker {
    value: date,
    placeholder: "Pick a due date".to_string(),
}

// Date Range
DateRangePicker {
    start_date: range_start,
    end_date: range_end,
}
