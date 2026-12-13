//! A 瀑布流's picture viewer: the picture grows out of its card to fill the window as the
//! page dims behind it, and shrinks back into the card on closing (into the card it is on
//! then, if that one is in view; otherwise it fades). ← → slide the pictures past like a
//! strip, as does a sideways swipe; the zoom, pan and keys are the document lightbox's
//! (`editor::image`, its actions and their bindings), and so is the dark glass of its controls.

use super::{Pic, RADIUS, decode_long};
use crate::app::Workspace;
use crate::editor::image::{LbClose, LbFit, LbNext, LbPrev, LbToggle, LbZoomIn, LbZoomOut, picture};
use crate::sidebar_drag::Fade;
use crate::theme;
use crate::ui::{ROW_RADIUS, TipExt, icon};
use gpui::{prelude::FluentBuilder, *};
use std::rc::Rc;
use web_time::Instant;

/// Opening and closing: a stiff spring a touch under critical, about 0.15 s, so the picture
/// lands at once with the faintest give.
const OPEN: Fade = Fade::new(0., 1000., 60.);
/// The strip sliding to the next picture: critical, about 0.13 s.
const SLIDE: Fade = Fade::new(0., 1200., 69.);
/// The page behind, at its darkest.
const DIM: f32 = 0.88;
/// Room kept around a fitted picture: the sides, and above and below for the name and controls.
const MARGIN_X: f32 = 48.;
const MARGIN_TOP: f32 = 64.;
const MARGIN_BOTTOM: f32 = 92.;
/// A sideways swipe this long turns the page.
const SWIPE: f32 = 70.;

pub(crate) struct Viewer {
    pics: Rc<Vec<Pic>>,
    /// The pictures in the page's order (indices into `pics`), and the one shown.
    order: Rc<Vec<usize>>,
    ix: usize,
    open: Fade,
    closing: bool,
    /// Shrunk all the way back: the page takes it away before it draws its cards next, so the
    /// card shows again in the frame the viewer leaves (the cards are drawn before the viewer).
    pub(super) ended: bool,
    /// The card it grew from, or shrinks to (window coordinates); none: it fades.
    from: Option<Bounds<Pixels>>,
    slide: Fade,
    /// The picture sliding away, and the side it leaves by (-1 left, 1 right).
    leaving: Option<(usize, f32)>,
    /// Over the fitted size, and the pan from the centre.
    zoom: f32,
    pan: (f32, f32),
    last: Instant,
    focus: FocusHandle,
    back: Option<FocusHandle>,
    press: Option<(Point<Pixels>, (f32, f32))>,
    moved: bool,
    swipe: (f32, Instant),
    /// The column width the cards decoded for: the card's own pixels are drawn under the
    /// larger ones until those come in.
    col: f32,
    /// The glass's colour now, on its way to the picture's (`glass`).
    tint: Option<Rgba>,
}

impl Viewer {
    fn pic(&self, ix: usize) -> &Pic { &self.pics[self.order[ix]] }
    /// The picture shown, then the next and the one before: decoded first, in that order.
    pub(super) fn near(&self) -> Vec<&Pic> {
        [Some(self.ix), self.ix.checked_add(1).filter(|i| *i < self.order.len()), self.ix.checked_sub(1)].into_iter().flatten().map(|i| self.pic(i)).collect()
    }
    fn key(&self) -> SharedString { self.pic(self.ix).path.to_string_lossy().into_owned().into() }
    /// The card left empty under the viewer: the picture is out of it.
    pub(super) fn hides(&self) -> Option<SharedString> { Some(self.key()) }
}

/// Pixel size of `p`, square when unknown.
fn dims(p: &Pic) -> (f32, f32) { if p.w == 0 || p.h == 0 { (1200., 1200.) } else { (p.w as f32, p.h as f32) } }

/// The scale that fits `p` in a `vw` × `vh` window, small pictures enlarged a little (as the
/// lightbox does), and the box it fills there.
fn fit(p: &Pic, vw: f32, vh: f32) -> (f32, [f32; 4]) {
    let (w, h) = dims(p);
    let cap: f32 = if w.min(h) < 400. { 2. } else if w.min(h) < 800. { 1.5 } else { 1. };
    let s = cap.min((vw - MARGIN_X * 2.).max(80.) / w).min((vh - MARGIN_TOP - MARGIN_BOTTOM).max(80.) / h);
    let (sw, sh) = (w * s, h * s);
    let cy = MARGIN_TOP + (vh - MARGIN_TOP - MARGIN_BOTTOM) / 2.;
    (s, [(vw - sw) / 2., cy - sh / 2., sw, sh])
}

/// The viewer's glass for a picture whose colours average `mean`: its hue, a little of its
/// saturation, kept dark so the white controls and the picture stand out on it.
fn glass(mean: Hsla) -> Rgba { hsla(mean.h, (mean.s * 0.85).min(0.42), 0.09 + 0.1 * mean.l, 1.).to_rgb() }

/// The long edge, in points, `p` is shown at fitted in a viewer `vw` × `vh`: what a card decodes
/// ahead under the pointer, so the viewer opens on it sharp.
pub(super) fn shown_long(p: &Pic, vw: f32, vh: f32) -> f32 { let [_, _, w, h] = fit(p, vw, vh).1; w.max(h) }

fn lerp(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] { std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t) }
fn rect(b: Bounds<Pixels>) -> [f32; 4] { [f32::from(b.origin.x), f32::from(b.origin.y), f32::from(b.size.width), f32::from(b.size.height)] }

impl Workspace {
    /// Opens picture `at` of `order` (`pics` by the page's order), growing from its card's box `from`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn open_picture(&mut self, _folder: &str, pics: Rc<Vec<Pic>>, order: Rc<Vec<usize>>, at: usize, from: Option<Bounds<Pixels>>, window: &mut Window, cx: &mut Context<Self>) {
        let mz = &self.folder_page.masonry;
        let focus = mz.viewer.borrow().as_ref().map(|v| v.focus.clone()).unwrap_or_else(|| cx.focus_handle());
        let back = window.focused(cx);
        let col = mz.motion.borrow().decode.0;
        *mz.viewer.borrow_mut() = Some(Viewer { pics, order, ix: at, open: OPEN.from(0., 1.), closing: false, ended: false, from, slide: SLIDE, leaving: None, zoom: 1., pan: (0., 0.),
            last: Instant::now(), focus: focus.clone(), back, press: None, moved: false, swipe: (0., Instant::now()), col, tint: None });
        window.focus(&focus, cx);
        cx.notify();
    }

    fn close_picture(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let shown = self.folder_page.masonry.motion.borrow().shown.clone();
        let mut v = self.folder_page.masonry.viewer.borrow_mut();
        let Some(v) = v.as_mut().filter(|v| !v.closing) else { return };
        v.closing = true;
        v.open.to = 0.;
        // into the card it is on now, where that is in view
        let vh = f32::from(window.viewport_size().height);
        v.from = shown.get(&v.key()).copied().filter(|b| f32::from(b.bottom()) > 0. && f32::from(b.top()) < vh);
        if let Some(b) = v.back.take() { window.focus(&b, cx); }
        cx.notify();
    }

    fn picture_go(&mut self, d: isize, window: &Window, cx: &mut Context<Self>) {
        let mut v = self.folder_page.masonry.viewer.borrow_mut();
        let Some(v) = v.as_mut().filter(|v| !v.closing) else { return };
        let ix = v.ix as isize + d;
        if ix < 0 || ix as usize >= v.order.len() { return }
        let travel = f32::from(window.viewport_size().width) - self.folder_page.masonry.left.get() + 40.;
        let dir = d.signum() as f32;
        v.leaving = Some((v.ix, -dir));
        v.ix = ix as usize;
        // the new one comes in from the side the strip moves from
        v.slide = SLIDE.from(dir * travel, 0.);
        v.zoom = 1.;
        v.pan = (0., 0.);
        cx.notify();
    }

    fn picture_zoom(&mut self, factor: f32, cx: &mut Context<Self>) {
        let mut v = self.folder_page.masonry.viewer.borrow_mut();
        let Some(v) = v.as_mut() else { return };
        let z = (v.zoom * factor).clamp(1., 8.);
        let k = z / v.zoom;
        v.zoom = z;
        v.pan = (v.pan.0 * k, v.pan.1 * k);
        if z == 1. { v.pan = (0., 0.); }
        cx.notify();
    }

    /// 原始尺寸 and back: the picture one image pixel to a point, or fitted.
    fn picture_toggle(&mut self, window: &Window, cx: &mut Context<Self>) {
        let vp = window.viewport_size();
        let left = self.folder_page.masonry.left.get();
        let mut v = self.folder_page.masonry.viewer.borrow_mut();
        let Some(v) = v.as_mut() else { return };
        let (s, _) = fit(v.pic(v.ix), f32::from(vp.width) - left, f32::from(vp.height));
        v.zoom = if v.zoom > 1.01 { 1. } else { (1. / s).max(1.) };
        v.pan = (0., 0.);
        cx.notify();
    }

    /// The viewer over the window, while open or closing.
    pub(super) fn render_viewer(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let mut slot = self.folder_page.masonry.viewer.borrow_mut();
        let v = slot.as_mut()?;
        let now = Instant::now();
        let dt = now.duration_since(v.last).as_secs_f32().min(1. / 30.);
        v.last = now;
        let mut moving = v.open.step(dt);
        moving |= v.slide.step(dt);
        if v.closing && !moving { v.ended = true; window.request_animation_frame(); }
        if v.slide.p == 0. { v.leaving = None; }
        if moving { window.request_animation_frame(); }
        // over the content area only, from the sidebar's edge to the window's: the sidebar stays as it is
        let vp = window.viewport_size();
        let left = self.folder_page.masonry.left.get();
        let (vw, vh) = (f32::from(vp.width) - left, f32::from(vp.height));
        let e = v.open.p;
        let shown = e.clamp(0., 1.);
        // the picture's box: its fit, zoomed and panned, on its way from the card or back to it
        let place = |p: &Pic, zoom: f32, pan: (f32, f32)| {
            let (_, [x, y, w, h]) = fit(p, vw, vh);
            let (zw, zh) = (w * zoom, h * zoom);
            [x + w / 2. - zw / 2. + pan.0, y + h / 2. - zh / 2. + pan.1, zw, zh]
        };
        let cur = v.pic(v.ix);
        let target = place(cur, v.zoom, v.pan);
        let (r, alpha) = match v.from {
            Some(b) => { let mut b = rect(b); b[0] -= left; (lerp(b, target, e), 1.) }
            None => { let k = 0.92 + 0.08 * shown; let [x, y, w, h] = target; ([x + w * (1. - k) / 2., y + h * (1. - k) / 2., w * k, h * k], shown) }
        };
        let radius = RADIUS * (1. - shown);
        let col = v.col;
        let layer = |p: &Pic, r: [f32; 4], radius: f32, key: (&'static str, usize)| {
            let [x, y, w, h] = r;
            // the size it settles at (zoomed or not), not the size on the way, so the decode
            // a card began under the pointer is the one used
            let full = target[2].max(target[3]);
            div().id(key).absolute().left(px(x)).top(px(y)).w(px(w)).h(px(h))
                .child(picture(&p.path, decode_long(col, p.ratio())).absolute().inset_0().size_full().rounded(px(radius)).object_fit(ObjectFit::Cover))
                .child(picture(&p.path, full).absolute().inset_0().size_full().rounded(px(radius)).object_fit(ObjectFit::Cover))
        };
        let mut pics = div().absolute().inset_0().opacity(alpha);
        if !v.closing {
            for p in v.near().into_iter().skip(1) {
                pics = pics.child(crate::editor::image::picture_eager(&p.path, shown_long(p, vw, vh)).absolute().size_0().opacity(0.));
            }
        }
        let mut cur_r = r;
        cur_r[0] += v.slide.p;
        pics = pics.child(layer(cur, cur_r, radius, ("masonry-view", v.ix)));
        if let Some((ix, side)) = v.leaving {
            let travel = vw + 40.;
            let mut lr = place(v.pic(ix), 1., (0., 0.));
            lr[0] += v.slide.p + side * travel;
            pics = pics.child(layer(v.pic(ix), lr, 0., ("masonry-view", ix)));
        }
        let white = gpui::white();
        let chrome = (if v.closing { e } else { (e - 0.4) / 0.6 }).clamp(0., 1.);
        let close = div().id("masonry-view-close").absolute()
            .top(px(if cfg!(any(target_os = "windows", target_os = "linux")) { crate::app::HEADER_H + 12. } else { 20. })).right(px(20.)).size(px(40.)).rounded_full()
            .bg(theme::rgbaf(0x14, 0x15, 0x17, 0.6)).hover(|s| s.bg(theme::rgbaf(0x30, 0x33, 0x35, 0.75))).border_1().border_color(theme::rgbaf(255, 255, 255, 0.1))
            .flex().items_center().justify_center().cursor_pointer().opacity(chrome).child(icon("x", 20., white))
            .on_mouse_down(MouseButton::Left, cx.listener(|w, _, window, cx| { cx.stop_propagation(); w.close_picture(window, cx); }));
        type Act = fn(&mut Workspace, &mut Window, &mut Context<Workspace>);
        let tool = |key: &'static str, ic: &'static str, tip: &'static str, enabled: bool, f: Act| {
            div().id(key).size(px(28.)).mx(px(4.)).rounded(px(ROW_RADIUS)).flex().items_center().justify_center().tip_above(tip, None)
                // the zoom glyphs live with the document lightbox's, in editor-icons
                .child(if matches!(ic, "zoom-in" | "zoom-out" | "fit-page" | "one-to-one") { crate::editor_ui::icon(ic, 18., white) } else { icon(ic, 18., white) })
                .map(|d| if enabled {
                    d.cursor_pointer().hover(|s| s.bg(theme::rgbaf(255, 255, 255, 0.16))).on_mouse_down(MouseButton::Left, cx.listener(move |w, _, window, cx| { cx.stop_propagation(); f(w, window, cx); }))
                } else { d.opacity(0.4) })
        };
        let sep = || div().w(px(1.)).h(px(18.)).mx(px(8.)).my(px(2.)).bg(theme::rgbaf(255, 255, 255, 0.2));
        let label = |s: String, min: f32| div().min_w(px(min)).flex().justify_center().text_size(px(13.)).line_height(px(20.)).text_color(white).child(s);
        let (n, ix) = (v.order.len(), v.ix);
        let path = cur.path.clone();
        let pill = div().id("masonry-view-pill").h(px(44.)).px(px(10.)).rounded(px(12.)).bg(theme::rgbaf(0x14, 0x15, 0x17, 0.78)).border_1().border_color(theme::rgbaf(255, 255, 255, 0.1))
            .shadow(crate::design::shadow::popover()).flex().items_center().font_family(theme::ui_family())
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(tool("mv-prev", "chevron-left", crate::settings::text("上一张"), ix > 0, |w, window, cx| w.picture_go(-1, window, cx)))
            .child(label(format!("{}/{}", ix + 1, n), 0.))
            .child(tool("mv-next", "chevron-right", crate::settings::text("下一张"), ix + 1 < n, |w, window, cx| w.picture_go(1, window, cx)))
            .child(sep())
            .child(tool("mv-out", "zoom-out", crate::settings::text("缩小"), v.zoom > 1.001, |w, _, cx| w.picture_zoom(1. / 1.25, cx)))
            .child(label(format!("{}%", (fit(cur, vw, vh).0 * v.zoom * 100.).round() as i32), 44.))
            .child(tool("mv-in", "zoom-in", crate::settings::text("放大"), v.zoom < 8. - 1e-3, |w, _, cx| w.picture_zoom(1.25, cx)))
            .child(if v.zoom > 1.01 { tool("mv-size", "fit-page", crate::settings::text("适应页面"), true, |w, window, cx| w.picture_toggle(window, cx)) }
                else { tool("mv-size", "one-to-one", crate::settings::text("原始尺寸"), true, |w, window, cx| w.picture_toggle(window, cx)) })
            .child(sep())
            .child(div().id("mv-reveal").size(px(28.)).mx(px(4.)).rounded(px(ROW_RADIUS)).flex().items_center().justify_center().tip_above(crate::local_folders::show_in_files(), None)
                .child(icon("folder", 18., white)).cursor_pointer().hover(|s| s.bg(theme::rgbaf(255, 255, 255, 0.16)))
                .on_mouse_down(MouseButton::Left, move |_, _, cx| { cx.stop_propagation(); cx.reveal_path(&path); }));
        let pill = div().absolute().bottom(px(20.)).left_0().w(px(vw)).flex().justify_center().opacity(chrome).child(pill);
        let title = format!("{}{}", cur.name, if cur.w > 0 { format!("  ·  {} × {}", cur.w, cur.h) } else { String::new() });
        let title = div().absolute().top(px(26.)).left(px(80.)).right(px(80.)).flex().justify_center().opacity(chrome)
            .child(div().max_w_full().overflow_hidden().whitespace_nowrap().text_ellipsis().text_size(px(13.)).line_height(px(20.)).text_color(theme::rgbaf(255, 255, 255, 0.85)).child(title));
        // the glass takes the picture's colour, easing over as the pictures turn
        let goal = crate::editor::image::tiny(&cur.path).map(|(_, c)| glass(c)).or(v.tint).unwrap_or_else(|| glass(hsla(0., 0., 0., 1.)));
        let now_tint = match v.tint {
            Some(t) => {
                let k = 1. - (-dt / 0.09).exp();
                let n = Rgba { r: t.r + (goal.r - t.r) * k, g: t.g + (goal.g - t.g) * k, b: t.b + (goal.b - t.b) * k, a: 1. };
                if (n.r - goal.r).abs() + (n.g - goal.g).abs() + (n.b - goal.b).abs() > 0.003 { window.request_animation_frame(); n } else { goal }
            }
            None => goal,
        };
        v.tint = Some(now_tint);
        let focus = v.focus.clone();
        drop(slot);
        let layer = div().id("masonry-viewer").key_context("Lightbox").track_focus(&focus).occlude().relative().w(px(vw)).h(px(vh)).overflow_hidden()
            .bg(Rgba { a: DIM * shown, ..now_tint })
            .on_action(cx.listener(|w, _: &LbClose, window, cx| w.close_picture(window, cx)))
            .on_action(cx.listener(|w, _: &LbPrev, window, cx| w.picture_go(-1, window, cx)))
            .on_action(cx.listener(|w, _: &LbNext, window, cx| w.picture_go(1, window, cx)))
            .on_action(cx.listener(|w, _: &LbZoomIn, _, cx| w.picture_zoom(1.25, cx)))
            .on_action(cx.listener(|w, _: &LbZoomOut, _, cx| w.picture_zoom(1. / 1.25, cx)))
            .on_action(cx.listener(|w, _: &LbToggle, window, cx| w.picture_toggle(window, cx)))
            .on_action(cx.listener(|w, _: &LbFit, _, cx| { if let Some(v) = w.folder_page.masonry.viewer.borrow_mut().as_mut() { v.zoom = 1.; v.pan = (0., 0.); } cx.notify(); }))
            .on_mouse_down(MouseButton::Left, cx.listener(|w, ev: &MouseDownEvent, _, _| {
                if let Some(v) = w.folder_page.masonry.viewer.borrow_mut().as_mut() { v.press = Some((ev.position, v.pan)); v.moved = false; }
            }))
            .on_mouse_move(cx.listener(|w, ev: &MouseMoveEvent, _, cx| {
                let mut slot = w.folder_page.masonry.viewer.borrow_mut();
                let Some(v) = slot.as_mut() else { return };
                let Some((from, pan)) = v.press else { return };
                if ev.pressed_button != Some(MouseButton::Left) { v.press = None; return }
                let d = ev.position - from;
                if f32::from(d.x).hypot(f32::from(d.y)) > 5. { v.moved = true; }
                if v.zoom > 1. { v.pan = (pan.0 + f32::from(d.x), pan.1 + f32::from(d.y)); cx.notify(); }
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(|w, _: &MouseUpEvent, window, cx| {
                // a click without a drag, on the picture or around it, closes
                let click = w.folder_page.masonry.viewer.borrow_mut().as_mut().is_some_and(|v| v.press.take().is_some() && !v.moved);
                if click { w.close_picture(window, cx); }
            }))
            .on_scroll(cx.listener(|w, ev: &ScrollEvent, window, cx| {
                let (dx, dy) = match ev.delta { ScrollDelta::Pixels(p) => (f32::from(p.x), f32::from(p.y)), ScrollDelta::Lines(l) => (l.x * 40., l.y * 40.) };
                if ev.modifiers.control || ev.modifiers.platform {
                    let f = 1. + dy.abs() / if ev.modifiers.control { 100. } else { 400. };
                    return w.picture_zoom(if dy > 0. { f } else { 1. / f }, cx);
                }
                let turn = {
                    let mut slot = w.folder_page.masonry.viewer.borrow_mut();
                    let Some(v) = slot.as_mut() else { return };
                    if v.zoom > 1. { v.pan = (v.pan.0 + dx, v.pan.1 + dy); cx.notify(); return }
                    // a sideways swipe turns once; its momentum doesn't turn again
                    if v.swipe.1.elapsed().as_secs_f32() > 0.45 && dx.abs() > dy.abs() { v.swipe.0 += dx; }
                    if v.swipe.0.abs() > SWIPE { let d = if v.swipe.0 < 0. { 1 } else { -1 }; v.swipe = (0., Instant::now()); Some(d) } else { None }
                };
                if let Some(d) = turn { w.picture_go(d, window, cx); }
            }))
            .child(pics).child(title).child(close).child(pill);
        Some(deferred(anchored().position_mode(AnchoredPositionMode::Window).position(point(px(left), px(0.))).child(layer)).with_priority(10).into_any_element())
    }
}
