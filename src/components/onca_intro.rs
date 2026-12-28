use gtk::cairo;
use gtk::glib;
use gtk::prelude::*;
use std::cell::{Cell, RefCell};
use std::f64::consts::PI;
use std::rc::Rc;

const INTRO_DURATION_SECS: f64 = 2.25;
const MORPH_DURATION_SECS: f64 = 0.38;
const SHEEN_PERIOD_SECS: f64 = 5.5;
const SHEEN_SWEEP_SECS: f64 = 0.9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmblemMode {
    WelcomeHero,
    WelcomeWizard,
    Home,
    Servers,
    Settings,
}

#[derive(Clone, Copy, Debug)]
struct EmblemPose {
    cx: f64,
    cy: f64,
    scale: f64,
    opacity: f64,
    wordmark_opacity: f64,
}

impl EmblemPose {
    fn lerp(self, target: Self, t: f64) -> Self {
        let k = t.clamp(0.0, 1.0);
        Self {
            cx: self.cx + (target.cx - self.cx) * k,
            cy: self.cy + (target.cy - self.cy) * k,
            scale: self.scale + (target.scale - self.scale) * k,
            opacity: self.opacity + (target.opacity - self.opacity) * k,
            wordmark_opacity: self.wordmark_opacity
                + (target.wordmark_opacity - self.wordmark_opacity) * k,
        }
    }
}

struct EmblemState {
    mode: EmblemMode,
    from_pose: Option<EmblemPose>,
    current_pose: Option<EmblemPose>,
    morph_start_us: Option<i64>,
    morph_progress: f64,
    morph_from_corner: bool,
    intro_start_us: Option<i64>,
    intro_elapsed: f64,
    last_frame_us: Option<i64>,
    hero_anchor: Option<glib::WeakRef<gtk::Widget>>,
}

#[derive(Clone)]
pub struct OncaEmblem {
    pub widget: gtk::DrawingArea,
    state: Rc<RefCell<EmblemState>>,
    reduced_motion: Rc<Cell<bool>>,
}

impl OncaEmblem {
    pub fn new(initial_mode: EmblemMode) -> Self {
        let area = gtk::DrawingArea::builder()
            .hexpand(true)
            .vexpand(true)
            .can_target(false)
            .can_focus(false)
            .focusable(false)
            .build();

        let reduced = !animations_enabled();
        let initial_elapsed = if reduced || initial_mode != EmblemMode::WelcomeHero {
            INTRO_DURATION_SECS
        } else {
            0.0
        };

        let state = Rc::new(RefCell::new(EmblemState {
            mode: initial_mode,
            from_pose: None,
            current_pose: None,
            morph_start_us: None,
            morph_progress: 1.0,
            morph_from_corner: false,
            intro_start_us: None,
            intro_elapsed: initial_elapsed,
            last_frame_us: None,
            hero_anchor: None,
        }));
        let reduced_motion = Rc::new(Cell::new(reduced));

        if let Some(settings) = gtk::Settings::default() {
            settings.connect_notify_local(
                Some("gtk-enable-animations"),
                glib::clone!(
                    #[weak]
                    area,
                    #[strong]
                    state,
                    #[strong]
                    reduced_motion,
                    move |settings, _| {
                        let reduced = !settings.is_gtk_enable_animations();
                        reduced_motion.set(reduced);
                        if reduced {
                            let mut st = state.borrow_mut();
                            st.morph_progress = 1.0;
                            st.from_pose = None;
                            st.intro_elapsed = INTRO_DURATION_SECS;
                        }
                        area.queue_draw();
                    }
                ),
            );
        }

        area.set_draw_func({
            let state = Rc::clone(&state);
            let reduced_motion = Rc::clone(&reduced_motion);
            move |widget, cr, width, height| {
                draw_emblem(
                    widget,
                    cr,
                    f64::from(width),
                    f64::from(height),
                    &state,
                    reduced_motion.get(),
                );
            }
        });

        area.add_tick_callback({
            let state = Rc::clone(&state);
            let reduced_motion = Rc::clone(&reduced_motion);
            move |widget, clock| {
                let now = clock.frame_time();
                let reduced = reduced_motion.get();
                let mut st = state.borrow_mut();
                st.last_frame_us = Some(now);

                if reduced {
                    let was_animating =
                        st.morph_progress < 1.0 || st.intro_elapsed < INTRO_DURATION_SECS;
                    st.morph_progress = 1.0;
                    st.from_pose = None;
                    st.intro_elapsed = INTRO_DURATION_SECS;
                    if was_animating {
                        widget.queue_draw();
                    }
                    return glib::ControlFlow::Continue;
                }

                let mut needs_redraw = false;

                if st.morph_progress < 1.0 {
                    let start = *st.morph_start_us.get_or_insert(now);
                    let secs = ((now - start).max(0) as f64) / 1_000_000.0;
                    st.morph_progress = (secs / MORPH_DURATION_SECS).clamp(0.0, 1.0);
                    if st.morph_progress >= 1.0 {
                        st.from_pose = None;
                    }
                    needs_redraw = true;
                }

                if st.mode == EmblemMode::WelcomeHero {
                    let start = *st.intro_start_us.get_or_insert(now);
                    let secs = ((now - start).max(0) as f64) / 1_000_000.0;
                    st.intro_elapsed = secs;
                    if secs <= INTRO_DURATION_SECS + 0.1 {
                        needs_redraw = true;
                    } else {
                        let cycle = (secs - INTRO_DURATION_SECS) % SHEEN_PERIOD_SECS;
                        if cycle < SHEEN_SWEEP_SECS + 0.05 {
                            needs_redraw = true;
                        }
                    }
                } else {
                    let cycle = ((now.max(0) as f64) / 1_000_000.0) % (SHEEN_PERIOD_SECS * 1.4);
                    if cycle < SHEEN_SWEEP_SECS + 0.05 {
                        needs_redraw = true;
                    }
                }

                if needs_redraw {
                    widget.queue_draw();
                }
                glib::ControlFlow::Continue
            }
        });

        Self {
            widget: area,
            state,
            reduced_motion,
        }
    }

    pub fn set_hero_anchor(&self, anchor: &impl IsA<gtk::Widget>) {
        self.state.borrow_mut().hero_anchor = Some(anchor.upcast_ref::<gtk::Widget>().downgrade());
        self.widget.queue_draw();
    }

    pub fn set_mode(&self, next_mode: EmblemMode) {
        let reduced = self.reduced_motion.get();
        let mut st = self.state.borrow_mut();
        if st.mode == next_mode {
            return;
        }
        let from_corner = st.mode != EmblemMode::WelcomeHero;
        st.mode = next_mode;
        if reduced {
            st.from_pose = None;
            st.morph_progress = 1.0;
            st.morph_start_us = None;
            st.morph_from_corner = false;
            st.intro_elapsed = INTRO_DURATION_SECS;
        } else {
            let current = st.current_pose;
            st.from_pose = current;
            st.morph_progress = if current.is_some() { 0.0 } else { 1.0 };
            st.morph_start_us = st.last_frame_us;
            st.morph_from_corner = from_corner && next_mode == EmblemMode::WelcomeHero;
        }
        drop(st);
        self.widget.queue_draw();
    }

    pub fn replay_hero_intro(&self) {
        let reduced = self.reduced_motion.get();
        let mut st = self.state.borrow_mut();
        let was_other_mode = st.mode != EmblemMode::WelcomeHero;
        st.mode = EmblemMode::WelcomeHero;
        if reduced {
            st.from_pose = None;
            st.morph_progress = 1.0;
            st.morph_start_us = None;
            st.morph_from_corner = false;
            st.intro_start_us = None;
            st.intro_elapsed = INTRO_DURATION_SECS;
        } else {
            if was_other_mode {
                let current = st.current_pose;
                st.from_pose = current;
                st.morph_progress = if current.is_some() { 0.0 } else { 1.0 };
                st.morph_start_us = st.last_frame_us;
                st.morph_from_corner = true;
            } else {
                st.from_pose = None;
                st.morph_progress = 1.0;
                st.morph_start_us = None;
                st.morph_from_corner = false;
            }
            st.intro_start_us = None;
            st.intro_elapsed = 0.0;
        }
        drop(st);
        self.widget.queue_draw();
    }
}

fn animations_enabled() -> bool {
    gtk::Settings::default().is_none_or(|settings| settings.is_gtk_enable_animations())
}

fn has_left_window_controls() -> bool {
    gtk::Settings::default()
        .and_then(|settings| settings.gtk_decoration_layout())
        .is_some_and(|layout| has_left_controls_in_layout(&layout))
}

fn has_left_controls_in_layout(layout: &str) -> bool {
    let Some((left, _)) = layout.split_once(':') else {
        return false;
    };
    left.split(',').any(|token| {
        matches!(
            token.trim(),
            "close" | "minimize" | "maximize" | "menu" | "appmenu"
        )
    })
}

fn hero_anchor_center(overlay: &gtk::DrawingArea, state: &EmblemState) -> Option<(f64, f64)> {
    let anchor = state.hero_anchor.as_ref()?.upgrade()?;
    if !anchor.is_mapped() {
        return None;
    }
    let bounds = anchor.compute_bounds(overlay)?;
    if bounds.width() < 20.0 || bounds.height() < 20.0 {
        return None;
    }
    let cx = f64::from(bounds.x()) + f64::from(bounds.width()) * 0.5;
    let cy = f64::from(bounds.y()) + f64::from(bounds.height()) * 0.44;
    Some((cx, cy))
}

fn target_pose(
    mode: EmblemMode,
    width: f64,
    height: f64,
    hero_center: Option<(f64, f64)>,
    left_controls: bool,
) -> EmblemPose {
    match mode {
        EmblemMode::WelcomeHero => {
            let unit = (width.min(height) / 620.0).clamp(0.92, 1.20);
            let (cx, cy) = hero_center.unwrap_or((width * 0.5, height * 0.36));
            EmblemPose {
                cx,
                cy,
                scale: unit,
                opacity: 1.0,
                wordmark_opacity: 1.0,
            }
        }
        EmblemMode::WelcomeWizard => EmblemPose {
            cx: 38.0,
            cy: 34.0,
            scale: 0.21,
            opacity: 0.94,
            wordmark_opacity: 0.0,
        },
        EmblemMode::Home | EmblemMode::Servers | EmblemMode::Settings => {
            let (scale, opacity) = match mode {
                EmblemMode::Home => (0.172, 0.96),
                EmblemMode::Servers => (0.164, 0.88),
                EmblemMode::Settings => (0.164, 0.86),
                _ => (0.172, 0.96),
            };
            if left_controls {
                EmblemPose {
                    cx: (width - 36.0).max(36.0),
                    cy: (height - 30.0).max(30.0),
                    scale: scale * 1.12,
                    opacity: opacity * 0.84,
                    wordmark_opacity: 0.0,
                }
            } else {
                EmblemPose {
                    cx: 30.0,
                    cy: 23.0,
                    scale,
                    opacity,
                    wordmark_opacity: 0.0,
                }
            }
        }
    }
}

fn ease_out_cubic(t: f64) -> f64 {
    let u = 1.0 - t.clamp(0.0, 1.0);
    1.0 - u * u * u
}

fn ease_out_quint(t: f64) -> f64 {
    let u = 1.0 - t.clamp(0.0, 1.0);
    1.0 - u * u * u * u * u
}

fn cubic_bezier(
    p0: (f64, f64),
    p1: (f64, f64),
    p2: (f64, f64),
    p3: (f64, f64),
    t: f64,
) -> (f64, f64) {
    let u = 1.0 - t;
    let uu = u * u;
    let tt = t * t;
    let x = uu * u * p0.0 + 3.0 * uu * t * p1.0 + 3.0 * u * tt * p2.0 + tt * t * p3.0;
    let y = uu * u * p0.1 + 3.0 * uu * t * p1.1 + 3.0 * u * tt * p2.1 + tt * t * p3.1;
    (x, y)
}

fn quad_to(cr: &cairo::Context, cx: f64, cy: f64, x2: f64, y2: f64) {
    let (x0, y0) = cr.current_point().unwrap_or((0.0, 0.0));
    let c1x = x0 + (2.0 / 3.0) * (cx - x0);
    let c1y = y0 + (2.0 / 3.0) * (cy - y0);
    let c2x = x2 + (2.0 / 3.0) * (cx - x2);
    let c2y = y2 + (2.0 / 3.0) * (cy - y2);
    cr.curve_to(c1x, c1y, c2x, c2y, x2, y2);
}

fn draw_emblem(
    overlay: &gtk::DrawingArea,
    cr: &cairo::Context,
    width: f64,
    height: f64,
    state_cell: &Rc<RefCell<EmblemState>>,
    reduced_motion: bool,
) {
    if width <= 1.0 || height <= 1.0 {
        return;
    }

    let (mode, pose, hero_pose, elapsed, morph_e, morph_from_corner, now_secs) = {
        let mut st = state_cell.borrow_mut();
        let hero_center = hero_anchor_center(overlay, &st);
        let left_controls = has_left_window_controls();
        let hero_pose = target_pose(
            EmblemMode::WelcomeHero,
            width,
            height,
            hero_center,
            left_controls,
        );
        let target = target_pose(st.mode, width, height, hero_center, left_controls);
        let morph_e = if reduced_motion || st.morph_progress >= 1.0 {
            1.0
        } else {
            ease_out_cubic(st.morph_progress)
        };
        let pose = match st.from_pose {
            Some(from) if morph_e < 1.0 => from.lerp(target, morph_e),
            _ => target,
        };
        st.current_pose = Some(pose);
        let now_secs = (st.last_frame_us.unwrap_or(0).max(0) as f64) / 1_000_000.0;
        (
            st.mode,
            pose,
            hero_pose,
            st.intro_elapsed,
            morph_e,
            st.morph_from_corner,
            now_secs,
        )
    };

    let unit = pose.scale;
    let cx = pose.cx;
    let cy = pose.cy;
    let base_alpha = pose.opacity;

    let (ring_t, leap_raw, leap_t, idle_sheen, word_t, sub_t) =
        if reduced_motion || mode != EmblemMode::WelcomeHero {
            let corner_sheen = if reduced_motion {
                -1.0
            } else {
                let cycle = now_secs % (SHEEN_PERIOD_SECS * 1.4);
                if cycle < SHEEN_SWEEP_SECS {
                    cycle / SHEEN_SWEEP_SECS
                } else {
                    -1.0
                }
            };
            (1.0, 1.0, 1.0, corner_sheen, 1.0, 1.0)
        } else {
            let ring_t = if morph_from_corner {
                1.0
            } else {
                ease_out_cubic((elapsed / 0.55).clamp(0.0, 1.0))
            };
            let leap_delay = if morph_from_corner { 0.20 } else { 0.28 };
            let leap_raw = ((elapsed - leap_delay) / 1.12).clamp(0.0, 1.0);
            let leap_t = ease_out_quint(leap_raw);
            let sheen_t = ((elapsed - 1.18) / 0.85).clamp(0.0, 1.0);
            let idle_sheen = if elapsed > INTRO_DURATION_SECS {
                let cycle = (elapsed - INTRO_DURATION_SECS) % SHEEN_PERIOD_SECS;
                if cycle < SHEEN_SWEEP_SECS {
                    cycle / SHEEN_SWEEP_SECS
                } else {
                    -1.0
                }
            } else if sheen_t > 0.0 && sheen_t < 1.0 {
                sheen_t
            } else {
                -1.0
            };
            let word_t = ease_out_cubic(((elapsed - 1.15) / 0.60).clamp(0.0, 1.0));
            let sub_t = ease_out_cubic(((elapsed - 1.40) / 0.52).clamp(0.0, 1.0));
            (ring_t, leap_raw, leap_t, idle_sheen, word_t, sub_t)
        };

    let glow_factor = pose.wordmark_opacity.clamp(0.0, 1.0);
    if glow_factor > 0.01 {
        let glow_alpha =
            (0.22 * ring_t + 0.14 * (1.0 - (leap_t - 0.72).abs() * 2.5).max(0.0)) * glow_factor;
        let glow = cairo::RadialGradient::new(cx, cy, 8.0 * unit, cx, cy, 145.0 * unit);
        glow.add_color_stop_rgba(0.0, 0.88, 0.93, 0.99, glow_alpha);
        glow.add_color_stop_rgba(0.5, 0.58, 0.66, 0.78, glow_alpha * 0.35);
        glow.add_color_stop_rgba(1.0, 0.04, 0.05, 0.07, 0.0);
        let _ = cr.set_source(&glow);
        cr.arc(cx, cy, 145.0 * unit, 0.0, 2.0 * PI);
        let _ = cr.fill();
    }

    let _ = cr.save();
    cr.translate(cx - 5.3 * unit, cy - 4.4 * unit);
    let ring_scale = unit * (0.64 + 0.36 * ring_t) * 0.44;
    let ring_angle = (-32.0 + 12.0 * ring_t).to_radians();
    cr.rotate(ring_angle);
    cr.scale(ring_scale, ring_scale);
    draw_slashed_gunmetal_ring(cr, ring_t * base_alpha, idle_sheen);
    let _ = cr.restore();

    let effective_leap = if mode == EmblemMode::WelcomeHero {
        leap_t
    } else {
        leap_t.max(morph_e)
    };
    let show_jaguar = mode != EmblemMode::WelcomeHero || leap_raw > 0.0;
    if show_jaguar {
        let pos = cubic_bezier(
            (-185.0 * unit, 132.0 * unit),
            (-76.0 * unit, -62.0 * unit),
            (32.0 * unit, -30.0 * unit),
            (1.8 * unit, 7.9 * unit),
            effective_leap,
        );
        let pitch_deg = -40.0 * (1.0 - effective_leap) + (-26.0) * effective_leap;
        let leap_scale = unit * (0.76 + 0.24 * effective_leap) * 0.484;
        let leap_alpha = if mode == EmblemMode::WelcomeHero {
            (leap_raw / 0.16).clamp(0.0, 1.0) * base_alpha
        } else {
            base_alpha
        };

        let _ = cr.save();
        cr.translate(cx + pos.0 - 2.0 * unit, cy + pos.1 + 7.0 * unit);
        cr.rotate(pitch_deg.to_radians());
        cr.scale(leap_scale, leap_scale);
        cr.set_fill_rule(cairo::FillRule::EvenOdd);
        trace_jaguar_path(cr);
        cr.set_source_rgba(0.01, 0.02, 0.05, 0.56 * leap_alpha);
        let _ = cr.fill();
        let _ = cr.restore();

        let _ = cr.save();
        cr.translate(cx + pos.0, cy + pos.1);
        cr.rotate(pitch_deg.to_radians());
        cr.scale(leap_scale, leap_scale);
        draw_chrome_jaguar(cr, leap_alpha, idle_sheen);
        let _ = cr.restore();
    }

    let wm_gate = ((pose.wordmark_opacity - 0.50) / 0.50).clamp(0.0, 1.0);
    let wm_vis = (wm_gate * word_t).clamp(0.0, 1.0);
    if wm_vis > 0.01 {
        let hu = hero_pose.scale;
        let word_y = hero_pose.cy + (84.0 + (1.0 - word_t) * 14.0) * hu;
        let title_size = 28.0 * hu;
        let title_layout = pangocairo::functions::create_layout(cr);
        let mut title_font = pango::FontDescription::from_string(
            "Michroma, Eurostile, Orbitron, Syncopate, Archivo, sans-serif",
        );
        title_font.set_weight(pango::Weight::Ultrabold);
        title_font.set_absolute_size(title_size * f64::from(pango::SCALE));
        title_layout.set_font_description(Some(&title_font));
        let title_attrs = pango::AttrList::new();
        title_attrs.insert(pango::AttrInt::new_letter_spacing(
            (title_size * 0.34 * f64::from(pango::SCALE)).round() as i32,
        ));
        title_layout.set_attributes(Some(&title_attrs));
        title_layout.set_text("ONCA");

        let (ink, logical) = title_layout.pixel_extents();
        let tx = hero_pose.cx - (f64::from(ink.x()) + f64::from(ink.width()) * 0.5);
        let ty = word_y;

        let _ = cr.save();
        cr.move_to(tx, ty + 2.5 * hu);
        pangocairo::functions::layout_path(cr, &title_layout);
        cr.set_source_rgba(0.008, 0.024, 0.090, 0.78 * wm_vis);
        let _ = cr.fill();

        cr.move_to(tx, ty);
        pangocairo::functions::layout_path(cr, &title_layout);
        let ink_left = tx + f64::from(ink.x());
        let ink_top = ty + f64::from(ink.y());
        let ink_w = f64::from(ink.width()).max(1.0);
        let ink_h = f64::from(ink.height()).max(1.0);
        let metal = cairo::LinearGradient::new(ink_left, ink_top, ink_left, ink_top + ink_h);
        metal.add_color_stop_rgba(0.00, 1.000, 1.000, 1.000, wm_vis);
        metal.add_color_stop_rgba(0.32, 0.945, 0.961, 0.976, wm_vis);
        metal.add_color_stop_rgba(0.62, 0.796, 0.835, 0.882, wm_vis);
        metal.add_color_stop_rgba(1.00, 0.580, 0.639, 0.722, wm_vis);
        let _ = cr.set_source(&metal);
        let _ = cr.fill_preserve();

        if idle_sheen >= 0.0 {
            let _ = cr.save();
            cr.clip_preserve();
            let sweep = ink_left - ink_w * 0.4 + idle_sheen * (ink_w * 1.8);
            let band = cairo::LinearGradient::new(
                sweep - 34.0 * hu,
                ink_top,
                sweep + 34.0 * hu,
                ink_top + ink_h,
            );
            band.add_color_stop_rgba(0.0, 1.0, 1.0, 1.0, 0.0);
            band.add_color_stop_rgba(0.5, 1.0, 1.0, 1.0, 0.72 * wm_vis);
            band.add_color_stop_rgba(1.0, 1.0, 1.0, 1.0, 0.0);
            let _ = cr.set_source(&band);
            cr.rectangle(ink_left - 8.0, ink_top - 8.0, ink_w + 16.0, ink_h + 16.0);
            let _ = cr.fill();
            let _ = cr.restore();
        }

        cr.set_source_rgba(1.0, 1.0, 1.0, 0.34 * wm_vis);
        cr.set_line_width(0.55 * hu);
        let _ = cr.stroke();
        let _ = cr.restore();

        let sub_vis = (wm_gate * sub_t).clamp(0.0, 1.0);
        if sub_vis > 0.01 {
            let sub_size = 11.0 * hu;
            let sub_layout = pangocairo::functions::create_layout(cr);
            let mut sub_font = pango::FontDescription::from_string("JetBrains Mono, monospace");
            sub_font.set_weight(pango::Weight::Medium);
            sub_font.set_absolute_size(sub_size * f64::from(pango::SCALE));
            sub_layout.set_font_description(Some(&sub_font));
            let sub_attrs = pango::AttrList::new();
            sub_attrs.insert(pango::AttrInt::new_letter_spacing(
                (sub_size * 0.12 * f64::from(pango::SCALE)).round() as i32,
            ));
            sub_attrs.insert(pango::AttrFontFeatures::new("tnum"));
            sub_layout.set_attributes(Some(&sub_attrs));
            sub_layout.set_text("RTX ULTRA  ·  VULKAN ENGINE");

            let (sub_ink, _) = sub_layout.pixel_extents();
            let sx = hero_pose.cx - (f64::from(sub_ink.x()) + f64::from(sub_ink.width()) * 0.5);
            let sy = ty + f64::from(logical.height()) + 6.0 * hu;
            cr.set_source_rgba(0.58, 0.65, 0.74, 0.90 * sub_vis);
            cr.move_to(sx, sy);
            pangocairo::functions::show_layout(cr, &sub_layout);
        }
    }
}

fn rounded_rect_path(cr: &cairo::Context, x: f64, y: f64, w: f64, h: f64, r: f64, ccw: bool) {
    if !ccw {
        cr.move_to(x + r, y);
        cr.line_to(x + w - r, y);
        cr.arc(x + w - r, y + r, r, -PI * 0.5, 0.0);
        cr.line_to(x + w, y + h - r);
        cr.arc(x + w - r, y + h - r, r, 0.0, PI * 0.5);
        cr.line_to(x + r, y + h);
        cr.arc(x + r, y + h - r, r, PI * 0.5, PI);
        cr.line_to(x, y + r);
        cr.arc(x + r, y + r, r, PI, PI * 1.5);
        cr.close_path();
    } else {
        cr.move_to(x + r, y);
        cr.arc_negative(x + r, y + r, r, -PI * 0.5, -PI);
        cr.line_to(x, y + h - r);
        cr.arc_negative(x + r, y + h - r, r, PI, PI * 0.5);
        cr.line_to(x + w - r, y + h);
        cr.arc_negative(x + w - r, y + h - r, r, PI * 0.5, 0.0);
        cr.line_to(x + w, y + r);
        cr.arc_negative(x + w - r, y + r, r, 0.0, -PI * 0.5);
        cr.close_path();
    }
}

fn trace_claw_slashes(cr: &cairo::Context) {
    cr.new_path();
    cr.move_to(-12.0, -128.0);
    quad_to(cr, 30.0, -96.0, 74.0, -46.0);
    quad_to(cr, 20.0, -80.0, -12.0, -128.0);
    cr.close_path();

    cr.move_to(22.0, -130.0);
    quad_to(cr, 76.0, -90.0, 128.0, -30.0);
    quad_to(cr, 66.0, -72.0, 22.0, -130.0);
    cr.close_path();

    cr.move_to(60.0, -130.0);
    quad_to(cr, 98.0, -100.0, 128.0, -62.0);
    quad_to(cr, 88.0, -88.0, 60.0, -130.0);
    cr.close_path();
}

fn draw_slashed_gunmetal_ring(cr: &cairo::Context, alpha: f64, sheen_t: f64) {
    cr.push_group();
    let _ = cr.save();
    cr.translate(0.0, 10.0);
    cr.set_fill_rule(cairo::FillRule::EvenOdd);
    rounded_rect_path(cr, -118.0, -118.0, 236.0, 236.0, 24.0, false);
    rounded_rect_path(cr, -43.0, -44.0, 86.0, 88.0, 9.0, true);
    cr.set_source_rgba(0.008, 0.024, 0.090, 0.46 * alpha);
    let _ = cr.fill();
    cr.set_operator(cairo::Operator::Clear);
    trace_claw_slashes(cr);
    let _ = cr.fill();
    let _ = cr.restore();
    let _ = cr.pop_group_to_source();
    let _ = cr.paint();

    cr.push_group();
    cr.set_fill_rule(cairo::FillRule::EvenOdd);
    rounded_rect_path(cr, -118.0, -118.0, 236.0, 236.0, 24.0, false);
    rounded_rect_path(cr, -43.0, -44.0, 86.0, 88.0, 9.0, true);

    let gunmetal = cairo::LinearGradient::new(-90.0, -104.0, 90.0, 104.0);
    gunmetal.add_color_stop_rgba(0.00, 0.392, 0.455, 0.545, alpha);
    gunmetal.add_color_stop_rgba(0.28, 0.278, 0.333, 0.412, alpha);
    gunmetal.add_color_stop_rgba(0.56, 0.200, 0.255, 0.333, alpha);
    gunmetal.add_color_stop_rgba(0.82, 0.118, 0.161, 0.231, alpha);
    gunmetal.add_color_stop_rgba(1.00, 0.059, 0.090, 0.165, alpha);
    let _ = cr.set_source(&gunmetal);
    let _ = cr.fill_preserve();

    let facet = cairo::LinearGradient::new(-118.0, -118.0, 118.0, 118.0);
    facet.add_color_stop_rgba(0.00, 0.796, 0.835, 0.882, 0.44 * alpha);
    facet.add_color_stop_rgba(0.34, 0.392, 0.455, 0.545, 0.12 * alpha);
    facet.add_color_stop_rgba(0.70, 0.059, 0.090, 0.165, 0.0);
    facet.add_color_stop_rgba(1.00, 0.580, 0.639, 0.722, 0.24 * alpha);
    let _ = cr.set_source(&facet);
    let _ = cr.fill_preserve();

    if sheen_t >= 0.0 {
        let _ = cr.save();
        cr.clip_preserve();
        let sweep = -220.0 + sheen_t * 440.0;
        let band = cairo::LinearGradient::new(sweep - 56.0, -130.0, sweep + 56.0, 130.0);
        band.add_color_stop_rgba(0.0, 1.0, 1.0, 1.0, 0.0);
        band.add_color_stop_rgba(0.5, 0.92, 0.95, 0.99, 0.46 * alpha);
        band.add_color_stop_rgba(1.0, 1.0, 1.0, 1.0, 0.0);
        let _ = cr.set_source(&band);
        cr.rectangle(-140.0, -140.0, 280.0, 280.0);
        let _ = cr.fill();
        let _ = cr.restore();
    }
    cr.new_path();

    rounded_rect_path(cr, -115.0, -115.0, 230.0, 230.0, 21.5, false);
    let outer_bevel = cairo::LinearGradient::new(-115.0, -115.0, 115.0, 115.0);
    outer_bevel.add_color_stop_rgba(0.00, 0.945, 0.961, 0.976, 0.96 * alpha);
    outer_bevel.add_color_stop_rgba(0.44, 0.796, 0.835, 0.882, 0.72 * alpha);
    outer_bevel.add_color_stop_rgba(0.76, 0.278, 0.333, 0.412, 0.74 * alpha);
    outer_bevel.add_color_stop_rgba(1.00, 0.796, 0.835, 0.882, 0.88 * alpha);
    let _ = cr.set_source(&outer_bevel);
    cr.set_line_width(3.2);
    let _ = cr.stroke();

    rounded_rect_path(cr, -45.0, -46.0, 90.0, 92.0, 10.5, false);
    let inner_bevel = cairo::LinearGradient::new(45.0, 46.0, -45.0, -46.0);
    inner_bevel.add_color_stop_rgba(0.00, 0.796, 0.835, 0.882, 0.92 * alpha);
    inner_bevel.add_color_stop_rgba(0.48, 0.200, 0.255, 0.333, 0.82 * alpha);
    inner_bevel.add_color_stop_rgba(1.00, 0.008, 0.024, 0.090, 0.96 * alpha);
    let _ = cr.set_source(&inner_bevel);
    cr.set_line_width(3.2);
    let _ = cr.stroke();

    let _ = cr.save();
    cr.set_operator(cairo::Operator::Clear);
    trace_claw_slashes(cr);
    let _ = cr.fill();
    let _ = cr.restore();

    let _ = cr.pop_group_to_source();
    let _ = cr.paint();
}

fn trace_jaguar_path(cr: &cairo::Context) {
    cr.new_path();
    cr.move_to(84.0, -46.0);
    cr.line_to(75.0, -56.0);
    cr.curve_to(84.0, -59.0, 93.0, -58.0, 101.0, -52.0);
    cr.line_to(111.0, -57.0);
    cr.curve_to(116.0, -57.0, 119.0, -53.0, 119.0, -48.0);
    cr.line_to(127.0, -49.0);
    cr.line_to(138.0, -48.0);
    cr.line_to(145.0, -43.0);
    cr.line_to(159.0, -37.0);
    cr.curve_to(162.0, -34.0, 161.0, -28.0, 156.0, -26.0);
    cr.line_to(150.0, -25.0);
    cr.line_to(148.0, -18.0);
    cr.line_to(144.0, -24.0);
    cr.line_to(129.0, -22.0);
    cr.line_to(144.0, -16.0);
    cr.line_to(148.0, -13.0);
    cr.curve_to(145.0, -9.0, 138.0, -8.0, 128.0, -9.0);
    cr.line_to(112.0, -11.0);
    cr.line_to(96.0, -10.0);
    cr.curve_to(93.0, -9.0, 92.0, -6.0, 95.0, -4.0);
    cr.curve_to(116.0, -12.0, 140.0, -13.0, 163.0, -7.0);
    cr.line_to(178.0, 0.0);
    cr.curve_to(188.0, 4.0, 194.0, 11.0, 192.0, 20.0);
    cr.line_to(186.0, 24.0);
    cr.curve_to(186.0, 18.0, 184.0, 14.0, 180.0, 12.0);
    cr.line_to(181.0, 20.0);
    cr.line_to(174.0, 20.0);
    cr.curve_to(173.0, 14.0, 169.0, 9.0, 162.0, 7.0);
    cr.curve_to(148.0, 3.0, 132.0, 2.0, 117.0, 6.0);
    cr.line_to(108.0, 10.0);
    cr.curve_to(127.0, 16.0, 146.0, 25.0, 162.0, 36.0);
    cr.curve_to(170.0, 42.0, 174.0, 50.0, 169.0, 58.0);
    cr.line_to(163.0, 60.0);
    cr.curve_to(164.0, 54.0, 162.0, 50.0, 158.0, 47.0);
    cr.line_to(157.0, 54.0);
    cr.line_to(150.0, 53.0);
    cr.curve_to(150.0, 47.0, 146.0, 42.0, 139.0, 38.0);
    cr.curve_to(126.0, 30.0, 113.0, 26.0, 99.0, 24.0);
    cr.line_to(86.0, 24.0);
    cr.line_to(71.0, 34.0);
    cr.curve_to(54.0, 40.0, 36.0, 36.0, 18.0, 25.0);
    cr.curve_to(-2.0, 15.0, -22.0, 11.0, -40.0, 14.0);
    cr.curve_to(-51.0, 16.0, -58.0, 22.0, -63.0, 32.0);
    cr.line_to(-74.0, 47.0);
    cr.line_to(-88.0, 53.0);
    cr.line_to(-98.0, 62.0);
    cr.line_to(-104.0, 59.0);
    cr.line_to(-129.0, 70.0);
    cr.line_to(-137.0, 74.0);
    cr.line_to(-141.0, 80.0);
    cr.line_to(-146.0, 78.0);
    cr.line_to(-145.0, 73.0);
    cr.line_to(-153.0, 82.0);
    cr.curve_to(-160.0, 76.0, -159.0, 68.0, -150.0, 63.0);
    cr.line_to(-127.0, 54.0);
    cr.line_to(-100.0, 43.0);
    cr.curve_to(-92.0, 36.0, -89.0, 29.0, -91.0, 21.0);
    cr.curve_to(-115.0, 23.0, -139.0, 29.0, -160.0, 37.0);
    cr.line_to(-168.0, 41.0);
    cr.line_to(-172.0, 47.0);
    cr.line_to(-177.0, 45.0);
    cr.line_to(-176.0, 40.0);
    cr.line_to(-184.0, 48.0);
    cr.curve_to(-191.0, 42.0, -190.0, 34.0, -181.0, 29.0);
    cr.line_to(-157.0, 21.0);
    cr.line_to(-129.0, 10.0);
    cr.line_to(-117.0, 2.0);
    cr.curve_to(-105.0, -3.0, -95.0, -8.0, -89.0, -14.0);
    cr.curve_to(-106.0, -22.0, -128.0, -23.0, -154.0, -21.0);
    cr.curve_to(-182.0, -19.0, -206.0, -25.0, -223.0, -43.0);
    cr.line_to(-226.0, -47.0);
    cr.line_to(-220.0, -45.0);
    cr.curve_to(-205.0, -33.0, -184.0, -30.0, -156.0, -32.0);
    cr.curve_to(-126.0, -34.0, -99.0, -36.0, -70.0, -31.0);
    cr.curve_to(-42.0, -26.0, -14.0, -27.0, 14.0, -36.0);
    cr.curve_to(40.0, -44.0, 58.0, -52.0, 72.0, -51.0);
    cr.curve_to(78.0, -51.0, 82.0, -49.0, 84.0, -46.0);
    cr.close_path();

    cr.move_to(122.0, -42.0);
    cr.line_to(140.0, -39.0);
    cr.line_to(129.0, -36.0);
    cr.close_path();
}

fn draw_chrome_jaguar(cr: &cairo::Context, alpha: f64, sheen_t: f64) {
    cr.set_fill_rule(cairo::FillRule::EvenOdd);
    trace_jaguar_path(cr);
    let base = cairo::LinearGradient::new(-76.0, -60.0, 44.0, 81.0);
    base.add_color_stop_rgba(0.00, 1.000, 1.000, 1.000, alpha);
    base.add_color_stop_rgba(0.20, 0.973, 0.980, 0.988, alpha);
    base.add_color_stop_rgba(0.46, 0.796, 0.835, 0.882, alpha);
    base.add_color_stop_rgba(0.70, 0.392, 0.455, 0.545, alpha);
    base.add_color_stop_rgba(0.88, 0.200, 0.255, 0.333, alpha);
    base.add_color_stop_rgba(1.00, 0.278, 0.333, 0.412, alpha);
    let _ = cr.set_source(&base);
    let _ = cr.fill_preserve();

    let _ = cr.save();
    cr.clip_preserve();
    cr.set_fill_rule(cairo::FillRule::Winding);

    cr.new_path();
    cr.move_to(-228.0, -48.0);
    cr.curve_to(-205.0, -32.0, -176.0, -31.0, -144.0, -32.0);
    cr.curve_to(-112.0, -33.0, -86.0, -34.0, -56.0, -29.0);
    cr.curve_to(-24.0, -24.0, 6.0, -30.0, 42.0, -42.0);
    cr.line_to(80.0, -54.0);
    cr.line_to(114.0, -60.0);
    cr.line_to(162.0, -37.0);
    cr.line_to(158.0, -26.0);
    cr.curve_to(134.0, -31.0, 112.0, -34.0, 86.0, -34.0);
    cr.curve_to(54.0, -34.0, 22.0, -24.0, -16.0, -18.0);
    cr.curve_to(-56.0, -12.0, -96.0, -20.0, -142.0, -23.0);
    cr.curve_to(-180.0, -25.0, -208.0, -28.0, -228.0, -42.0);
    cr.close_path();
    let top_blade = cairo::LinearGradient::new(-182.0, -60.0, 114.0, -12.0);
    top_blade.add_color_stop_rgba(0.00, 1.0, 1.0, 1.0, alpha);
    top_blade.add_color_stop_rgba(0.52, 0.973, 0.980, 0.988, 0.84 * alpha);
    top_blade.add_color_stop_rgba(1.00, 0.796, 0.835, 0.882, 0.0);
    let _ = cr.set_source(&top_blade);
    let _ = cr.fill();

    cr.new_path();
    cr.move_to(28.0, -36.0);
    cr.curve_to(56.0, -42.0, 84.0, -36.0, 108.0, -19.0);
    cr.curve_to(128.0, -7.0, 156.0, -8.0, 190.0, 8.0);
    cr.line_to(186.0, 20.0);
    cr.curve_to(156.0, 4.0, 126.0, 0.0, 98.0, 8.0);
    cr.curve_to(74.0, 15.0, 50.0, 15.0, 28.0, 3.0);
    cr.curve_to(14.0, -6.0, 14.0, -28.0, 28.0, -36.0);
    cr.close_path();
    let shoulder = cairo::LinearGradient::new(40.0, -40.0, 160.0, 20.0);
    shoulder.add_color_stop_rgba(0.00, 1.0, 1.0, 1.0, 0.90 * alpha);
    shoulder.add_color_stop_rgba(0.44, 0.886, 0.910, 0.941, 0.34 * alpha);
    shoulder.add_color_stop_rgba(1.00, 0.278, 0.333, 0.412, 0.0);
    let _ = cr.set_source(&shoulder);
    let _ = cr.fill();

    cr.new_path();
    cr.move_to(-86.0, -24.0);
    cr.curve_to(-60.0, -20.0, -44.0, -4.0, -54.0, 22.0);
    cr.curve_to(-62.0, 40.0, -78.0, 49.0, -98.0, 56.0);
    cr.line_to(-146.0, 76.0);
    cr.line_to(-148.0, 62.0);
    cr.line_to(-100.0, 42.0);
    cr.curve_to(-82.0, 32.0, -73.0, 14.0, -78.0, -4.0);
    cr.curve_to(-82.0, -13.0, -89.0, -18.0, -96.0, -20.0);
    cr.close_path();
    let haunch = cairo::LinearGradient::new(-128.0, -24.0, -64.0, 76.0);
    haunch.add_color_stop_rgba(0.00, 1.0, 1.0, 1.0, 0.84 * alpha);
    haunch.add_color_stop_rgba(0.48, 0.796, 0.835, 0.882, 0.26 * alpha);
    haunch.add_color_stop_rgba(1.00, 0.200, 0.255, 0.333, 0.0);
    let _ = cr.set_source(&haunch);
    let _ = cr.fill();

    cr.new_path();
    cr.move_to(105.0, 9.0);
    cr.curve_to(126.0, 16.0, 148.0, 26.0, 174.0, 44.0);
    cr.line_to(166.0, 64.0);
    cr.line_to(112.0, 32.0);
    cr.line_to(94.0, 24.0);
    cr.curve_to(96.0, 17.0, 100.0, 12.0, 105.0, 9.0);
    cr.close_path();
    let far_fore = cairo::LinearGradient::new(94.0, 9.0, 174.0, 64.0);
    far_fore.add_color_stop_rgba(0.00, 0.118, 0.161, 0.231, 0.0);
    far_fore.add_color_stop_rgba(0.32, 0.118, 0.161, 0.231, 0.48 * alpha);
    far_fore.add_color_stop_rgba(1.00, 0.059, 0.090, 0.165, 0.72 * alpha);
    let _ = cr.set_source(&far_fore);
    let _ = cr.fill();

    cr.new_path();
    cr.move_to(-89.0, -14.0);
    cr.curve_to(-112.0, -2.0, -144.0, 12.0, -192.0, 30.0);
    cr.line_to(-190.0, 50.0);
    cr.curve_to(-146.0, 34.0, -116.0, 25.0, -91.0, 21.0);
    cr.curve_to(-88.0, 10.0, -88.0, -2.0, -89.0, -14.0);
    cr.close_path();
    let far_hind = cairo::LinearGradient::new(-88.0, -6.0, -192.0, 42.0);
    far_hind.add_color_stop_rgba(0.00, 0.118, 0.161, 0.231, 0.0);
    far_hind.add_color_stop_rgba(0.32, 0.118, 0.161, 0.231, 0.46 * alpha);
    far_hind.add_color_stop_rgba(1.00, 0.059, 0.090, 0.165, 0.70 * alpha);
    let _ = cr.set_source(&far_hind);
    let _ = cr.fill();

    cr.new_path();
    cr.move_to(-212.0, 14.0);
    cr.curve_to(-150.0, 10.0, -78.0, 4.0, -16.0, 7.0);
    cr.curve_to(32.0, 10.0, 70.0, 18.0, 110.0, 12.0);
    cr.curve_to(138.0, 8.0, 164.0, 10.0, 198.0, 24.0);
    cr.line_to(198.0, 92.0);
    cr.line_to(-212.0, 92.0);
    cr.close_path();
    let under = cairo::LinearGradient::new(0.0, 6.0, 0.0, 92.0);
    under.add_color_stop_rgba(0.00, 0.200, 0.255, 0.333, 0.0);
    under.add_color_stop_rgba(0.42, 0.118, 0.161, 0.231, 0.52 * alpha);
    under.add_color_stop_rgba(0.84, 0.059, 0.090, 0.165, 0.86 * alpha);
    under.add_color_stop_rgba(1.00, 0.200, 0.255, 0.333, 0.62 * alpha);
    let _ = cr.set_source(&under);
    let _ = cr.fill();

    cr.new_path();
    cr.move_to(-220.0, -45.0);
    cr.curve_to(-205.0, -33.0, -184.0, -30.0, -156.0, -32.0);
    cr.curve_to(-126.0, -34.0, -99.0, -36.0, -70.0, -31.0);
    cr.curve_to(-42.0, -26.0, -14.0, -27.0, 14.0, -36.0);
    cr.curve_to(40.0, -44.0, 58.0, -52.0, 72.0, -51.0);
    cr.curve_to(78.0, -51.0, 82.0, -49.0, 84.0, -46.0);
    cr.line_to(75.0, -56.0);
    cr.curve_to(84.0, -59.0, 93.0, -58.0, 101.0, -52.0);
    cr.line_to(111.0, -57.0);
    cr.curve_to(116.0, -57.0, 119.0, -53.0, 119.0, -48.0);
    cr.line_to(127.0, -49.0);
    cr.line_to(138.0, -48.0);
    cr.line_to(145.0, -43.0);
    cr.line_to(159.0, -37.0);
    cr.move_to(95.0, -4.0);
    cr.curve_to(116.0, -12.0, 140.0, -13.0, 163.0, -7.0);
    cr.line_to(178.0, 0.0);
    cr.curve_to(188.0, 4.0, 194.0, 11.0, 192.0, 20.0);
    cr.move_to(108.0, 10.0);
    cr.curve_to(127.0, 16.0, 146.0, 25.0, 162.0, 36.0);
    cr.curve_to(170.0, 42.0, 174.0, 50.0, 169.0, 58.0);
    let platinum_rim = cairo::LinearGradient::new(-220.0, -60.0, 194.0, 60.0);
    platinum_rim.add_color_stop_rgba(0.00, 1.0, 1.0, 1.0, alpha);
    platinum_rim.add_color_stop_rgba(0.60, 0.973, 0.980, 0.988, 0.96 * alpha);
    platinum_rim.add_color_stop_rgba(1.00, 0.886, 0.910, 0.941, 0.82 * alpha);
    let _ = cr.set_source(&platinum_rim);
    cr.set_line_width(2.2);
    cr.set_line_cap(cairo::LineCap::Round);
    cr.set_line_join(cairo::LineJoin::Round);
    let _ = cr.stroke();

    if sheen_t >= 0.0 {
        let sweep = -260.0 + sheen_t * 520.0;
        let band = cairo::LinearGradient::new(sweep - 55.0, -70.0, sweep + 55.0, 75.0);
        band.add_color_stop_rgba(0.0, 1.0, 1.0, 1.0, 0.0);
        band.add_color_stop_rgba(0.5, 1.0, 1.0, 1.0, 0.82 * alpha);
        band.add_color_stop_rgba(1.0, 1.0, 1.0, 1.0, 0.0);
        let _ = cr.set_source(&band);
        cr.rectangle(-240.0, -80.0, 460.0, 180.0);
        let _ = cr.fill();
    }
    let _ = cr.restore();

    trace_jaguar_path(cr);
    let edge = cairo::LinearGradient::new(-226.0, -60.0, 194.0, 81.0);
    edge.add_color_stop_rgba(0.00, 0.580, 0.639, 0.722, 0.78 * alpha);
    edge.add_color_stop_rgba(0.48, 0.278, 0.333, 0.412, 0.62 * alpha);
    edge.add_color_stop_rgba(1.00, 0.059, 0.090, 0.165, 0.82 * alpha);
    let _ = cr.set_source(&edge);
    cr.set_line_width(1.15);
    cr.set_line_join(cairo::LineJoin::Round);
    let _ = cr.stroke();

    cr.new_path();
    cr.move_to(122.0, -42.0);
    cr.line_to(140.0, -39.0);
    cr.line_to(129.0, -36.0);
    cr.close_path();
    cr.set_source_rgba(0.118, 0.161, 0.231, 0.72 * alpha);
    cr.set_line_width(0.95);
    cr.set_line_join(cairo::LineJoin::Round);
    let _ = cr.stroke();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_left_side_window_controls_from_gtk_layout() {
        assert!(!has_left_controls_in_layout(":minimize,maximize,close"));
        assert!(!has_left_controls_in_layout("icon:minimize,maximize,close"));
        assert!(!has_left_controls_in_layout(":close"));
        assert!(has_left_controls_in_layout("close,minimize,maximize:"));
        assert!(has_left_controls_in_layout("close:menu"));
        assert!(has_left_controls_in_layout("menu:close"));
    }

    #[test]
    fn interpolates_emblem_poses_smoothly_and_keeps_corner_badges_clear() {
        let hero = target_pose(EmblemMode::WelcomeHero, 920.0, 680.0, None, false);
        let corner = target_pose(EmblemMode::Home, 920.0, 680.0, None, false);
        let mid = hero.lerp(corner, ease_out_cubic(0.5));

        assert!(hero.scale > corner.scale * 4.0);
        assert!(mid.scale < hero.scale && mid.scale > corner.scale);
        assert!(corner.cx < 60.0 && corner.cy < 35.0);
        assert_eq!(hero.wordmark_opacity, 1.0);
        assert_eq!(corner.wordmark_opacity, 0.0);

        let fallback = target_pose(EmblemMode::Settings, 920.0, 680.0, None, true);
        assert!(fallback.cx > 850.0 && fallback.cy > 620.0);
    }
}
