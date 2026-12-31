//! Shared UI components for the B-astro applications.
use std::{f32::consts::TAU, time::Duration};

use b_astro_core::{locate, Longitude};
use gpui_kit::*;

const SIZE: f32 = 320.;
const RADIUS: f32 = 130.;
const DOT: f32 = 22.;

/// A point travelling once around the zodiac.
pub struct Orbit;

impl Render for Orbit {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sky = div().relative().size(px(SIZE)).with_animation(
            "orbit",
            Animation::new(Duration::from_secs(24)).repeat(),
            |sky, progress| {
                let degrees = (progress * 360.) as u32;
                let here = locate(Longitude::from_dms(degrees, 0, 0));
                // 0deg sits at 9 0'clock and moves anticlockwise.
                let angle = progress * TAU;
                let x = SIZE / 2. - RADIUS * angle.cos();
                let y = SIZE / 2. + RADIUS * angle.sin();

                sky.child(
                    div()
                        .absolute()
                        .left(px(x - DOT / 2.))
                        .top(px(y - DOT / 2.))
                        .size(px(DOT))
                        .rounded_full()
                        .bg(rgb(0xffc857)),
                )
                .child(
                    div()
                        .size_full()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .child(format!("{degrees}°"))
                        .child(format!("{:?}", here.rashi))
                        .child(here.nakshatra.name()),
                )
            },
        );

        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(0x0b0d1a))
            .text_color(rgb(0xf4f1ff))
            .child(sky)
    }
}

/// Shared startup for desktop and web.
pub fn start(cx: &mut App) {
    gpui_kit::init(cx);
    gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| Orbit)).detach();
}
