use dioxus::prelude::*;
use shadow_icons::{Icon, IconKind};

/// Pure, lightweight, dependency-free representation for calendar dates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    /// Calendar year (e.g., 2026).
    pub year: i32,
    /// Month (1..=12).
    pub month: u32,
    /// Day of the month (1..=31).
    pub day: u32,
}

impl Date {
    /// Creates a new date, clamping the day to the valid limits of the month.
    #[must_use]
    pub fn new(year: i32, month: u32, day: u32) -> Self {
        let m = month.clamp(1, 12);
        let max_d = Self::days_in_month(year, m);
        let d = day.clamp(1, max_d);
        Self {
            year,
            month: m,
            day: d,
        }
    }

    /// Returns `true` if the year is a leap year.
    #[must_use]
    pub const fn is_leap_year(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
    }

    /// Computes the total number of days in a given month and year.
    #[must_use]
    pub const fn days_in_month(year: i32, month: u32) -> u32 {
        match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 => {
                if Self::is_leap_year(year) {
                    29
                } else {
                    28
                }
            }
            _ => 30,
        }
    }

    /// Computes the day of the week (0 = Monday, ..., 6 = Sunday).
    /// Uses Tomohiko Sakamoto's congruence algorithm.
    #[must_use]
    pub fn day_of_week(&self) -> u32 {
        let t = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        // Compute in i64: with `y` near `i32::MIN`, `y + y / 4` overflows i32.
        let mut y = self.year as i64;
        let m = self.month.clamp(1, 12);
        if m < 3 {
            y -= 1;
        }
        let dow_sun_zero =
            (y + y / 4 - y / 100 + y / 400 + t[(m - 1) as usize] as i64 + self.day as i64)
                .rem_euclid(7);
        // Convert from Sunday=0 to Monday=0 ... Sunday=6
        ((dow_sun_zero + 6).rem_euclid(7)) as u32
    }

    /// Formats the date as an ISO string (`YYYY-MM-DD`).
    #[must_use]
    pub fn format_iso(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    /// Formats the date in Italian standard (`DD/MM/YYYY`).
    #[must_use]
    pub fn format_it(&self) -> String {
        format!("{:02}/{:02}/{:04}", self.day, self.month, self.year)
    }

    /// Attempts to parse an ISO string (`YYYY-MM-DD`).
    #[must_use]
    pub fn parse_iso(s: &str) -> Option<Self> {
        let parts: Vec<&str> = s.trim().split('-').collect();
        if parts.len() != 3 {
            return None;
        }
        let y: i32 = parts[0].parse().ok()?;
        let m: u32 = parts[1].parse().ok()?;
        let d: u32 = parts[2].parse().ok()?;
        if (1..=12).contains(&m) && (1..=Self::days_in_month(y, m)).contains(&d) {
            Some(Self {
                year: y,
                month: m,
                day: d,
            })
        } else {
            None
        }
    }

    /// Returns the previous month. Year arithmetic saturates at `i32::MIN`
    /// instead of overflowing (issue #101).
    #[must_use]
    pub fn prev_month(&self) -> Self {
        if self.month == 1 {
            Self::new(self.year.saturating_sub(1), 12, 1)
        } else {
            Self::new(self.year, self.month - 1, 1)
        }
    }

    /// Returns the next month. Year arithmetic saturates at `i32::MAX`
    /// instead of overflowing (issue #101).
    #[must_use]
    pub fn next_month(&self) -> Self {
        if self.month == 12 {
            Self::new(self.year.saturating_add(1), 1, 1)
        } else {
            Self::new(self.year, self.month + 1, 1)
        }
    }

    /// English month name.
    #[must_use]
    pub const fn month_name(month: u32) -> &'static str {
        match month {
            1 => "January",
            2 => "February",
            3 => "March",
            4 => "April",
            5 => "May",
            6 => "June",
            7 => "July",
            8 => "August",
            9 => "September",
            10 => "October",
            11 => "November",
            12 => "December",
            _ => "",
        }
    }

    /// Month name in Italian.
    #[must_use]
    pub const fn month_name_it(month: u32) -> &'static str {
        match month {
            1 => "Gennaio",
            2 => "Febbraio",
            3 => "Marzo",
            4 => "Aprile",
            5 => "Maggio",
            6 => "Giugno",
            7 => "Luglio",
            8 => "Agosto",
            9 => "Settembre",
            10 => "Ottobre",
            11 => "Novembre",
            12 => "Dicembre",
            _ => "",
        }
    }
}

/// Navigation mode for the calendar view.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CalendarViewMode {
    /// Month days view (default).
    #[default]
    Day,
    /// Year's 12-month selection view.
    Month,
    /// 12-year window selection view.
    Year,
}

#[must_use]
fn is_date_disabled(date: Date, min_date: Option<Date>, max_date: Option<Date>) -> bool {
    min_date.is_some_and(|min| date < min) || max_date.is_some_and(|max| date > max)
}

#[must_use]
fn is_date_in_range(date: Date, range: Option<(Date, Date)>) -> bool {
    range.is_some_and(|(s, e)| {
        let (start, end) = if s <= e { (s, e) } else { (e, s) };
        date >= start && date <= end
    })
}

#[must_use]
fn is_range_boundary(date: Date, range: Option<(Date, Date)>) -> bool {
    range.is_some_and(|(s, e)| date == s || date == e)
}

#[must_use]
fn calendar_day_class(disabled: bool, is_selected: bool, in_range: bool) -> String {
    let mut day_class = String::from("sd-calendar-day");
    if disabled {
        day_class.push_str(" sd-calendar-day--disabled");
    }
    if is_selected {
        day_class.push_str(" sd-calendar-day--selected");
    } else if in_range {
        day_class.push_str(" sd-calendar-day--in-range");
    }
    day_class
}

#[must_use]
fn calendar_item_btn_class(is_selected: bool) -> &'static str {
    if is_selected {
        "sd-calendar-item-btn sd-calendar-item-btn--selected"
    } else {
        "sd-calendar-item-btn"
    }
}

#[must_use]
fn calendar_root_class(extra_class: &str) -> String {
    crate::util::join_classes(&["sd-calendar", extra_class])
}

#[must_use]
fn date_picker_wrap_class(extra_class: &str) -> String {
    crate::util::join_classes(&["sd-date-picker-wrap", extra_class])
}

#[must_use]
fn date_picker_box_class(disabled: bool) -> &'static str {
    if disabled {
        "sd-date-picker-input-box sd-date-picker-input-box--disabled"
    } else {
        "sd-date-picker-input-box"
    }
}

#[must_use]
fn year_range_start_for(year: i32) -> i32 {
    (year / 12) * 12
}

/// Steps the 12-year window start forward/backward by 12 years with saturating
/// arithmetic, so extreme years cannot overflow `i32` (issue #101).
#[must_use]
fn step_year_window(start: i32, forward: bool) -> i32 {
    if forward {
        start.saturating_add(12)
    } else {
        start.saturating_sub(12)
    }
}

/// Resolves a 1-based month number to the localized month name (#92).
#[must_use]
fn locale_month_name(locale: &crate::locale::Locale, month: u32) -> &str {
    if (1..=12).contains(&month) {
        locale
            .month_names
            .get((month - 1) as usize)
            .map(String::as_str)
            .unwrap_or("")
    } else {
        ""
    }
}

#[must_use]
fn format_single_date(value: Option<Date>) -> String {
    value.map(|d| d.format_it()).unwrap_or_default()
}

#[must_use]
fn format_date_range(start: Option<Date>, end: Option<Date>) -> String {
    match (start, end) {
        (Some(s), Some(e)) => format!(
            "{:02}/{:02}/{:04} — {:02}/{:02}/{:04}",
            s.day, s.month, s.year, e.day, e.month, e.year
        ),
        (Some(s), None) => format!("{:02}/{:02}/{:04} — ...", s.day, s.month, s.year),
        _ => String::new(),
    }
}

#[must_use]
fn compute_range_tuple(start: Option<Date>, end: Option<Date>) -> Option<(Date, Date)> {
    match (start, end) {
        (Some(s), Some(e)) => Some((s, e)),
        (Some(s), None) => Some((s, s)),
        _ => None,
    }
}

#[must_use]
fn apply_range_selection(
    cur_start: Option<Date>,
    cur_end: Option<Date>,
    picked: Date,
) -> (Option<Date>, Option<Date>, bool) {
    match (cur_start, cur_end) {
        (None, _) | (Some(_), Some(_)) => (Some(picked), None, false),
        (Some(s), None) => {
            if picked < s {
                (Some(picked), Some(s), true)
            } else {
                (Some(s), Some(picked), true)
            }
        }
    }
}

fn step_calendar_view(
    view_mode: CalendarViewMode,
    mut current_view: Signal<Date>,
    mut year_range_start: Signal<i32>,
    forward: bool,
) {
    match view_mode {
        CalendarViewMode::Day => {
            let next_val = if forward {
                current_view.read().next_month()
            } else {
                current_view.read().prev_month()
            };
            current_view.set(next_val);
        }
        CalendarViewMode::Month => {
            let cur = *current_view.read();
            let next_year = if forward {
                cur.year.saturating_add(1)
            } else {
                cur.year.saturating_sub(1)
            };
            current_view.set(Date::new(next_year, cur.month, 1.min(cur.day)));
        }
        CalendarViewMode::Year => {
            let start = *year_range_start.read();
            year_range_start.set(step_year_window(start, forward));
        }
    }
}

fn calendar_year_button(
    year: i32,
    mut year_range_start: Signal<i32>,
    mut view_mode: Signal<CalendarViewMode>,
) -> Element {
    rsx! {
        button {
            r#type: "button",
            class: "sd-calendar-title-btn",
            onclick: move |_| {
                year_range_start.set(year_range_start_for(year));
                view_mode.set(CalendarViewMode::Year);
            },
            "{year}"
        }
    }
}

/// Interactive monthly calendar grid with navigation and date or range selection.
#[component]
pub fn Calendar(
    /// Displayed month and year (default: selected date or 2026-10-01).
    #[props(default)]
    view_date: Option<Date>,
    /// Currently selected date (single-date mode).
    #[props(default)]
    selected: Option<Date>,
    /// Currently selected date range (range mode: start, end).
    #[props(default)]
    range: Option<(Date, Date)>,
    /// Callback invoked when a day is selected.
    #[props(default)]
    on_select: Option<EventHandler<Date>>,
    /// Minimum selectable date.
    #[props(default)]
    min_date: Option<Date>,
    /// Maximum selectable date.
    #[props(default)]
    max_date: Option<Date>,
    /// Additional CSS classes.
    #[props(default)]
    class: String,
) -> Element {
    let initial_view = view_date
        .or(selected)
        .or_else(|| range.map(|(s, _)| s))
        .unwrap_or(Date::new(2026, 10, 1));

    let mut current_view = use_signal(|| initial_view);
    let view = *current_view.read();
    let year = view.year;
    let month = view.month;

    let days_in_cur_month = Date::days_in_month(year, month);
    let start_dow = Date::new(year, month, 1).day_of_week();
    let prev = view.prev_month();
    let days_in_prev_month = Date::days_in_month(prev.year, prev.month);

    let mut view_mode = use_signal(|| CalendarViewMode::Day);
    let year_range_start = use_signal(|| year_range_start_for(year));
    let root_class = calendar_root_class(&class);
    let mode = *view_mode.read();
    let range_start = *year_range_start.read();
    let range_end = range_start.saturating_add(11);
    let locale = crate::locale::use_locale();

    rsx! {
        div { class: "{root_class}",
            // Calendar header (controls and titles conditional on view_mode)
            div { class: "sd-calendar-header",
                button {
                    r#type: "button",
                    class: "sd-calendar-nav-btn",
                    onclick: move |_| step_calendar_view(mode, current_view, year_range_start, false),
                    "aria-label": "{locale.previous}",
                    Icon { kind: IconKind::ChevronLeft, size: 16 }
                }

                match mode {
                    CalendarViewMode::Day => rsx! {
                        div { class: "sd-calendar-title-buttons",
                            button {
                                r#type: "button",
                                class: "sd-calendar-title-btn",
                                onclick: move |_| view_mode.set(CalendarViewMode::Month),
                                "{locale_month_name(&locale, month)}"
                            }
                            {calendar_year_button(year, year_range_start, view_mode)}
                        }
                    },
                    CalendarViewMode::Month => calendar_year_button(year, year_range_start, view_mode),
                    CalendarViewMode::Year => rsx! {
                        span { class: "sd-calendar-title", "{range_start} - {range_end}" }
                    },
                }

                button {
                    r#type: "button",
                    class: "sd-calendar-nav-btn",
                    onclick: move |_| step_calendar_view(mode, current_view, year_range_start, true),
                    "aria-label": "{locale.next}",
                    Icon { kind: IconKind::ChevronRight, size: 16 }
                }
            }

            // Conditional calendar body
            match mode {
                CalendarViewMode::Day => rsx! {
                    // Weekday header
                    div { class: "sd-calendar-weekdays",
                        for dow in &locale.weekday_short {
                            div { class: "sd-calendar-weekday", "{dow}" }
                        }
                    }

                    // Days grid
                    div { class: "sd-calendar-grid",
                        // Previous month days (for alignment)
                        for i in 0..start_dow {
                            div { class: "sd-calendar-day sd-calendar-day--outside",
                                "{days_in_prev_month - start_dow + i + 1}"
                            }
                        }

                        // Days of the current month
                        for day_num in 1..=days_in_cur_month {
                            {
                                let cell_date = Date::new(year, month, day_num);
                                let disabled = is_date_disabled(cell_date, min_date, max_date);
                                let is_sel = selected == Some(cell_date) || is_range_boundary(cell_date, range);
                                let in_rng = is_date_in_range(cell_date, range);
                                let day_class = calendar_day_class(disabled, is_sel, in_rng);

                                rsx! {
                                    button {
                                        key: "{day_num}",
                                        r#type: "button",
                                        disabled: disabled,
                                        class: "{day_class}",
                                        onclick: move |_| {
                                            if !disabled {
                                                if let Some(ref handler) = on_select {
                                                    handler.call(cell_date);
                                                }
                                            }
                                        },
                                        "{day_num}"
                                    }
                                }
                            }
                        }
                    }
                },
                CalendarViewMode::Month | CalendarViewMode::Year => {
                    let is_month = mode == CalendarViewMode::Month;
                    rsx! {
                        div { class: "sd-calendar-grid--items",
                            for i in 0i32..12 {
                                {
                                    let val = if is_month { i + 1 } else { range_start + i };
                                    let is_selected = if is_month { val as u32 == month } else { val == year };
                                    let btn_cls = calendar_item_btn_class(is_selected);
                                    let label: String = if is_month {
                                        locale_month_name(&locale, val as u32).to_string()
                                    } else {
                                        val.to_string()
                                    };

                                    rsx! {
                                        button {
                                            key: "{val}",
                                            r#type: "button",
                                            class: "{btn_cls}",
                                            onclick: move |_| {
                                                let cur = *current_view.read();
                                                if is_month {
                                                    current_view.set(Date::new(cur.year, val as u32, 1.min(cur.day)));
                                                    view_mode.set(CalendarViewMode::Day);
                                                } else {
                                                    current_view.set(Date::new(val, cur.month, 1.min(cur.day)));
                                                    view_mode.set(CalendarViewMode::Month);
                                                }
                                            },
                                            "{label}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn DatePickerShell(
    wrap_class: String,
    box_class: &'static str,
    disabled: bool,
    placeholder: String,
    display_text: String,
    show_clear: bool,
    mut is_open: Signal<bool>,
    on_clear: EventHandler<()>,
    children: Element,
) -> Element {
    rsx! {
        div { class: "{wrap_class}",
            div {
                class: "{box_class}",
                onclick: move |_| {
                    if !disabled {
                        is_open.toggle();
                    }
                },
                Icon { kind: IconKind::Calendar, size: 16, class: "sd-date-picker-icon" }
                input {
                    r#type: "text",
                    readonly: true,
                    disabled: disabled,
                    placeholder: "{placeholder}",
                    value: "{display_text}",
                    class: "sd-date-picker-input",
                }
                if show_clear {
                    button {
                        r#type: "button",
                        class: "sd-date-picker-clear-btn",
                        onclick: move |e| {
                            e.stop_propagation();
                            on_clear.call(());
                        },
                        Icon { kind: IconKind::X, size: 13 }
                    }
                }
            }

            if *is_open.read() {
                // Invisible click-catcher: any outside click closes the popup,
                // regardless of how it was opened (Closes the dismissal gap
                // reported in #160 where the range variant had no backdrop).
                div {
                    class: "sd-date-picker-backdrop",
                    onclick: move |_| is_open.set(false),
                }
                div {
                    class: "sd-date-picker-popup",
                    onkeydown: move |e: KeyboardEvent| {
                        // Escape always dismisses; it is not gated on any flag.
                        if e.key() == Key::Escape {
                            is_open.set(false);
                        }
                    },
                    {children}
                }
            }
        }
    }
}

/// Input field with a calendar popup for single-date selection.
#[component]
pub fn DatePicker(
    /// Reactive binding to the selected date value.
    #[props(optional)]
    value: Option<Signal<Option<Date>>>,
    /// Placeholder text for the input. Defaults to `locale.select_date`.
    #[props(optional)]
    placeholder: Option<String>,
    /// Whether to show the clear-selection button. Defaults to true.
    #[props(default = true)]
    clearable: bool,
    /// Whether the control is disabled. Defaults to false.
    #[props(default = false)]
    disabled: bool,
    /// Minimum selectable date.
    #[props(default)]
    min_date: Option<Date>,
    /// Maximum selectable date.
    #[props(default)]
    max_date: Option<Date>,
    /// Additional CSS classes.
    #[props(default)]
    class: String,
) -> Element {
    let mut value = crate::util::use_controllable_signal(value, || None);
    let locale = crate::locale::use_locale();
    let placeholder_text = placeholder.unwrap_or(locale.select_date);
    let mut is_open = use_signal(|| false);

    let selected_val = *value.read();
    let display_text = format_single_date(selected_val);

    rsx! {
        DatePickerShell {
            wrap_class: date_picker_wrap_class(&class),
            box_class: date_picker_box_class(disabled),
            disabled: disabled,
            placeholder: placeholder_text,
            display_text: display_text,
            show_clear: clearable && selected_val.is_some() && !disabled,
            is_open: is_open,
            on_clear: move |_| value.set(None),
            Calendar {
                selected: selected_val,
                min_date: min_date,
                max_date: max_date,
                on_select: move |selected_date| {
                    value.set(Some(selected_date));
                    is_open.set(false);
                },
            }
        }
    }
}

/// Interactive date range picker.
#[component]
pub fn DateRangePicker(
    /// Binding to the range start date.
    #[props(optional)]
    start_date: Option<Signal<Option<Date>>>,
    /// Binding to the range end date.
    #[props(optional)]
    end_date: Option<Signal<Option<Date>>>,
    /// Placeholder text. Defaults to `locale.select_range`.
    #[props(optional)]
    placeholder: Option<String>,
    /// Whether the control is disabled. Defaults to false.
    #[props(default = false)]
    disabled: bool,
    /// Additional CSS classes.
    #[props(default)]
    class: String,
) -> Element {
    let mut start_date = crate::util::use_controllable_signal(start_date, || None);
    let mut end_date = crate::util::use_controllable_signal(end_date, || None);
    let locale = crate::locale::use_locale();
    let placeholder_text = placeholder.unwrap_or(locale.select_range);
    let mut is_open = use_signal(|| false);

    let start_val = *start_date.read();
    let end_val = *end_date.read();
    let display_text = format_date_range(start_val, end_val);
    let range_tuple = compute_range_tuple(start_val, end_val);

    rsx! {
        DatePickerShell {
            wrap_class: date_picker_wrap_class(&class),
            box_class: date_picker_box_class(disabled),
            disabled: disabled,
            placeholder: placeholder_text,
            display_text: display_text,
            show_clear: (start_val.is_some() || end_val.is_some()) && !disabled,
            is_open: is_open,
            on_clear: move |_| {
                start_date.set(None);
                end_date.set(None);
                is_open.set(false);
            },
            Calendar {
                range: range_tuple,
                on_select: move |d: Date| {
                    let (new_start, new_end, close) =
                        apply_range_selection(*start_date.read(), *end_date.read(), d);
                    start_date.set(new_start);
                    end_date.set(new_end);
                    if close {
                        is_open.set(false);
                    }
                },
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn month_navigation_normal_cases() {
        let d = Date::new(2026, 3, 15);
        let prev = d.prev_month();
        assert_eq!((prev.year, prev.month), (2026, 2));
        let next = d.next_month();
        assert_eq!((next.year, next.month), (2026, 4));
    }

    #[test]
    fn year_boundary_navigation() {
        let jan = Date::new(2026, 1, 10);
        let prev = jan.prev_month();
        assert_eq!((prev.year, prev.month, prev.day), (2025, 12, 1));
        let dec = Date::new(2026, 12, 5);
        let next = dec.next_month();
        assert_eq!((next.year, next.month, next.day), (2027, 1, 1));
    }

    #[test]
    fn prev_month_at_i32_min_does_not_overflow() {
        let d = Date::new(i32::MIN, 1, 1);
        let prev = d.prev_month();
        // Saturating year: stays at i32::MIN instead of panicking in debug builds.
        assert_eq!(prev.year, i32::MIN);
        assert_eq!(prev.month, 12);
    }

    #[test]
    fn next_month_at_i32_max_does_not_overflow() {
        let d = Date::new(i32::MAX, 12, 31);
        let next = d.next_month();
        assert_eq!(next.year, i32::MAX);
        assert_eq!(next.month, 1);
    }

    #[test]
    fn day_of_week_at_extreme_years_does_not_overflow() {
        // m < 3 decrements the year internally: must saturate, not overflow.
        let d = Date::new(i32::MIN, 1, 1);
        let dow = d.day_of_week();
        assert!(dow <= 6);
    }

    #[test]
    fn year_window_stepping_saturates_both_directions() {
        assert_eq!(step_year_window(2020, true), 2032);
        assert_eq!(step_year_window(2020, false), 2008);
        // Extreme starts saturate instead of overflowing i32.
        assert_eq!(step_year_window(i32::MAX, true), i32::MAX);
        assert_eq!(step_year_window(i32::MIN, false), i32::MIN);
        assert_eq!(step_year_window(i32::MAX.saturating_sub(6), true), i32::MAX);
    }

    #[test]
    fn year_window_start_and_title_render_are_safe() {
        // Mirrors the calendar title rendering with saturating arithmetic.
        for year in [i32::MAX, i32::MIN, 0, 2026] {
            let start = year_range_start_for(year);
            let title_end = start.saturating_add(11);
            assert!(title_end >= start);
        }
    }
}
