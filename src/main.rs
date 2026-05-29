#![windows_subsystem = "windows"]
#![allow(dependency_on_unit_never_type_fallback)]

use windows_reactor::*;

fn main() -> Result<()> {
    App::new()
        .title("sample")
        .backdrop(Backdrop::Mica)
        .render(app)
}

fn app(cx: &mut RenderCx) -> Element {
    let (count, set_count) = cx.use_state(0);

    let increment_set_count = set_count.clone();
    let decrement_set_count = set_count.clone();

    let increment = move || {
        increment_set_count.call(count + 1);
    };

    let decrement = move || {
        decrement_set_count.call(count - 1);
    };

    vstack((
        text_block(format!("count = {count}"))
            .font_size(18.0)
            .bold()
            .horizontal_alignment(HorizontalAlignment::Center),
        hstack((
            button("+").on_click(increment).width(50.0),
            button("-").on_click(decrement).width(50.0),
        ))
        .spacing(4.0),
    ))
    .spacing(6.0)
    .vertical_alignment(VerticalAlignment::Center)
    .horizontal_alignment(HorizontalAlignment::Center)
    .into()
}
