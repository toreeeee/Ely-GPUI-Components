use std::panic::Location;

use gpui::{
    Animation, AnimationExt, AnyElement, App, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, ParentElement, Pixels, RenderOnce, Styled, Window,
    div, point,
};
use smallvec::SmallVec;

use super::{NUDGE, SLOW, duration, ease_out_cubic, lerp, spring};

/// The size a pop-in starts at, as a share of its own.
const FROM: f32 = 0.94;

/// Content that arrives once: it fades in, grows from a little smaller and rises into place, settling on a soft spring. Dialogs arrive this way.
///
/// It scales through the rem size, so rem lengths and text grow while hairline borders keep their pixel.
///
/// Platforms: all.
///
/// ```
/// use ely_core::motion::PopIn;
/// use gpui::ParentElement;
///
/// let card = PopIn::new("card").child("Saved.");
/// ```
#[derive(IntoElement)]
pub struct PopIn {
    id: ElementId,
    body: SmallVec<[AnyElement; 2]>,
}

impl PopIn {
    /// Arrives with its children under `id`, once per `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            body: SmallVec::new(),
        }
    }
}

impl ParentElement for PopIn {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(elements);
    }
}

impl RenderOnce for PopIn {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let start = Scaled {
            body: Some(self.body),
            child: None,
            scale: FROM,
            rise: NUDGE * 3.0,
            opacity: 0.0,
        };
        start.with_animation(
            self.id,
            Animation::new(duration(SLOW, cx)),
            |mut scaled, t| {
                let settle = spring(t);
                scaled.scale = lerp(FROM, 1.0, settle);
                scaled.rise = NUDGE * 3.0 * (1.0 - settle);
                scaled.opacity = ease_out_cubic((t * 2.0).min(1.0));
                scaled
            },
        )
    }
}

/// Lays out and draws its body at `scale` times the rem size, `rise` lower, at `opacity`.
struct Scaled {
    body: Option<SmallVec<[AnyElement; 2]>>,
    child: Option<AnyElement>,
    scale: f32,
    rise: Pixels,
    opacity: f32,
}

impl Element for Scaled {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let body = self.body.take().expect("a scaled element lays out once");
        let mut child = div()
            .opacity(self.opacity)
            .children(body)
            .into_any_element();
        let rem = window.rem_size() * self.scale;
        let layout = window.with_rem_size(Some(rem), |window| child.request_layout(window, cx));
        self.child = Some(child);
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let child = self.child.as_mut().expect("laid out before prepaint");
        let rem = window.rem_size() * self.scale;
        window.with_rem_size(Some(rem), |window| {
            window.with_element_offset(point(Pixels::ZERO, self.rise), |window| {
                child.prepaint(window, cx);
            })
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let child = self.child.as_mut().expect("prepainted before paint");
        let rem = window.rem_size() * self.scale;
        window.with_rem_size(Some(rem), |window| child.paint(window, cx));
    }
}
