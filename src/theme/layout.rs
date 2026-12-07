use egui::{Align, InnerResponse, Layout, Rect, Response, Sense, Ui, UiBuilder, Vec2, vec2};

use crate::theme::{UiLayouts, metrics};

/// Horizontal alignment of a row, or of an item within its share of a
/// [`HDistribution`]
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum HAlign {
    Left,
    Center,
    Right,
}

type HContent<'a, S> = Box<dyn FnMut(&mut Ui, &mut S) + 'a>;

struct HItem<'a, S> {
    align: HAlign,
    add_contents: HContent<'a, S>,
    width: f32,
}

/// The items of a row spread by [`UiLayouts::hdistribute`].
///
/// Items are drawn in the order in which they are added. `S` is the state
/// passed to [`UiLayouts::hdistribute`] and handed to every item.
pub struct HDistribution<'a, S> {
    items: Vec<HItem<'a, S>>,
    height: f32,
}

impl<'a, S> HDistribution<'a, S> {
    /// Creates an empty distribution with the default row height.
    pub fn new() -> Self {
        Self {
            items: vec![],
            height: metrics::CONTROL_HEIGHT,
        }
    }

    /// Creates an empty distribution with the given row height, in points.
    ///
    /// Items taller than `height` make the row grow.
    pub fn with_height(height: f32) -> Self {
        Self {
            items: vec![],
            height,
        }
    }

    /// Adds an item placed according to `align` within its share of the row.
    ///
    /// Prefer [`left`](Self::left), [`center`](Self::center) and
    /// [`right`](Self::right) unless the alignment is chosen at runtime.
    pub fn add(mut self, align: HAlign, add_contents: impl FnMut(&mut Ui, &mut S) + 'a) -> Self {
        self.items.push(HItem {
            align,
            add_contents: Box::new(add_contents),
            width: 0.0,
        });

        self
    }

    /// Adds an item aligned to the start of its share.
    pub fn left(self, add_contents: impl FnMut(&mut Ui, &mut S) + 'a) -> Self {
        self.add(HAlign::Left, add_contents)
    }

    /// Adds an item centered in its share.
    pub fn center(self, add_contents: impl FnMut(&mut Ui, &mut S) + 'a) -> Self {
        self.add(HAlign::Center, add_contents)
    }

    /// Adds an item aligned to the end of its share.
    pub fn right(self, add_contents: impl FnMut(&mut Ui, &mut S) + 'a) -> Self {
        self.add(HAlign::Right, add_contents)
    }
}

impl<'a, S> Default for HDistribution<'a, S> {
    fn default() -> Self {
        Self::new()
    }
}

impl UiLayouts for Ui {
    fn center_row<R>(
        &mut self,
        id_salt: impl egui::AsIdSalt,
        add_contents: impl FnOnce(&mut egui::Ui) -> R,
    ) -> InnerResponse<R> {
        let id = self.scope_id().with(id_salt);
        let last_width: Option<f32> = self.data(|d| d.get_temp(id));

        let response = self.horizontal(|ui| {
            let available = ui.available_width();

            let margin = match last_width {
                Some(w) if available.is_finite() => ((available - w) / 2.0).max(0.0),
                _ => 0.0,
            };
            ui.add_space(margin);

            let inner = ui.scope(|ui| add_contents(ui));

            let width = inner.response.rect.width();
            ui.data_mut(|d| d.insert_temp(id, width));

            if last_width.is_none_or(|w| (w - width).abs() > 0.1) {
                // the width has changed force repaint
                // ref: https://github.com/emilk/egui/pull/5059
                ui.ctx()
                    .request_discard("center_row: measured width changed")
            }

            inner
        });

        response.inner
    }

    fn halign<R>(
        &mut self,
        align: HAlign,
        mut add_contents: impl FnMut(&mut Ui) -> R,
    ) -> InnerResponse<R> {
        // Misura
        let mut child = self.new_child(
            UiBuilder::new()
                .max_rect(self.available_rect_before_wrap())
                .layout(Layout::top_down(Align::Min))
                .sizing_pass()
                .invisible(),
        );
        child.horizontal(|ui| add_contents(ui));

        let width = child.min_rect().width();
        let available = self.available_width();

        // In an unbounded space (e.g. a horizontal ScrollArea or an auto-sized
        // window) there is no right edge to align to: keep the content at the start.
        let offset = if available.is_finite() {
            match align {
                HAlign::Left => 0.0,
                HAlign::Center => (available - width) / 2.0,
                HAlign::Right => available - width,
            }
            .max(0.0)
        } else {
            0.0
        };

        // Disegna
        self.horizontal(|ui| {
            if offset > 0.0 {
                ui.add_space(offset);
            }

            add_contents(ui)
        })
    }

    fn hdistribute<S>(
        &mut self,
        state: &mut S,
        mut distribution: HDistribution<'_, S>,
    ) -> Response {
        let count = distribution.items.len();
        if count == 0 {
            let rect = Rect::from_min_size(self.cursor().min, Vec2::ZERO);
            return self.interact(
                rect,
                self.scope_id().with("hdistribute_empty"),
                Sense::hover(),
            );
        }

        // Misura
        for item in distribution.items.iter_mut() {
            let mut child = self.new_child(
                UiBuilder::new()
                    .max_rect(self.available_rect_before_wrap())
                    .layout(Layout::top_down(Align::Min))
                    .sizing_pass()
                    .invisible(),
            );
            child.horizontal(|ui| (item.add_contents)(ui, state));

            item.width = child.min_rect().width();
        }

        let total_width: f32 = distribution.items.iter().map(|i| i.width).sum();
        let available = self.available_width();
        let spacing = self.spacing().item_spacing.x * count.saturating_sub(1) as f32;
        let free_space = if available.is_finite() {
            (available - total_width - spacing).max(0.0)
        } else {
            0.0
        };
        let extra_per_item = free_space / count as f32;

        // Disegna
        let inner = self.horizontal(|ui| {
            for item in distribution.items.iter_mut() {
                let region = item.width + extra_per_item;
                let offset = match item.align {
                    HAlign::Center => (region - item.width) / 2.0,
                    HAlign::Right => region - item.width,
                    _ => 0.0,
                };
                ui.allocate_ui(vec2(region, distribution.height), |ui| {
                    ui.set_min_width(region);

                    ui.horizontal(|ui| {
                        if offset > 0.0 {
                            ui.add_space(offset.max(0.0));
                        }
                        (item.add_contents)(ui, state)
                    })
                });
            }
            ui.response()
        });
        inner.response
    }
}
