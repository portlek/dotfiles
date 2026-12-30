//! GTK3 / GLib / GDBus için elle yazılmış ince bağlama; sadece uygulamaların kullandığı kadarı.
//!
//! `Obj` ham işaretçi taşıdığı için Send değildir: arayüze yalnızca ana thread dokunur, diğer
//! thread'ler `post` ile ana döngüye iş bırakır. Pencereye eklenen widget'lar pencere yaşadıkça
//! yaşar; `destroy` edilen bir `Obj` bir daha kullanılmamalıdır.
use std::ffi::{CStr, CString, c_char, c_double, c_int, c_uint, c_ulong, c_void};
use std::ptr::null_mut;

pub type Ptr = *mut c_void;
type Callback = unsafe extern "C" fn();
type Notify = unsafe extern "C" fn(Ptr);

#[repr(C)]
struct TreeIter {
    stamp: c_int,
    data: [Ptr; 3],
}

#[repr(C)]
struct GList {
    data: Ptr,
    next: *mut GList,
    prev: *mut GList,
}

#[repr(C)]
struct GError {
    domain: u32,
    code: c_int,
    message: *mut c_char,
}

type MethodCall = unsafe extern "C" fn(Ptr, *const c_char, *const c_char, *const c_char, *const c_char, Ptr, Ptr, Ptr);
type GetProperty =
    unsafe extern "C" fn(Ptr, *const c_char, *const c_char, *const c_char, *const c_char, *mut *mut GError, Ptr) -> Ptr;

#[repr(C)]
struct InterfaceVTable {
    method_call: MethodCall,
    get_property: GetProperty,
    set_property: Ptr,
    padding: [Ptr; 8],
}

#[link(name = "glib-2.0")]
unsafe extern "C" {
    fn g_set_prgname(name: *const c_char);
    fn g_set_application_name(name: *const c_char);
    fn g_get_application_name() -> *const c_char;
    fn g_idle_add_full(prio: c_int, f: unsafe extern "C" fn(Ptr) -> c_int, data: Ptr, free: Notify) -> c_uint;
    fn g_timeout_add_full(prio: c_int, ms: c_uint, f: unsafe extern "C" fn(Ptr) -> c_int, data: Ptr, free: Notify) -> c_uint;
    fn g_list_free_full(list: *mut GList, free: Notify);
    fn g_error_free(e: *mut GError);
    fn g_quark_from_static_string(s: *const c_char) -> u32;
    fn g_error_new_literal(domain: u32, code: c_int, msg: *const c_char) -> *mut GError;
    fn g_variant_parse(ty: *const c_char, text: *const c_char, limit: *const c_char, end: *mut *const c_char, e: *mut *mut GError) -> Ptr;
    fn g_variant_unref(v: Ptr);
    fn g_variant_n_children(v: Ptr) -> usize;
    fn g_variant_get_child_value(v: Ptr, i: usize) -> Ptr;
    fn g_variant_get_int32(v: Ptr) -> c_int;
    fn g_variant_get_string(v: Ptr, len: *mut usize) -> *const c_char;
    fn g_variant_is_of_type(v: Ptr, ty: *const c_char) -> c_int;
}

#[link(name = "gobject-2.0")]
unsafe extern "C" {
    fn g_signal_connect_data(o: Ptr, sig: *const c_char, f: Callback, data: Ptr, free: Option<unsafe extern "C" fn(Ptr, Ptr)>, flags: c_int) -> c_ulong;
    fn g_object_get(o: Ptr, first: *const c_char, ...);
    fn g_object_set(o: Ptr, first: *const c_char, ...);
    fn g_object_unref(o: Ptr);
}

#[link(name = "gio-2.0")]
unsafe extern "C" {
    fn g_bus_get_sync(kind: c_int, cancel: Ptr, e: *mut *mut GError) -> Ptr;
    fn g_dbus_connection_get_unique_name(c: Ptr) -> *const c_char;
    fn g_dbus_node_info_new_for_xml(xml: *const c_char, e: *mut *mut GError) -> Ptr;
    fn g_dbus_node_info_lookup_interface(node: Ptr, name: *const c_char) -> Ptr;
    fn g_dbus_connection_register_object(c: Ptr, path: *const c_char, iface: Ptr, vt: *const InterfaceVTable, data: Ptr, free: Option<Notify>, e: *mut *mut GError) -> c_uint;
    fn g_dbus_connection_emit_signal(c: Ptr, dest: *const c_char, path: *const c_char, iface: *const c_char, sig: *const c_char, params: Ptr, e: *mut *mut GError) -> c_int;
    fn g_dbus_connection_call(c: Ptr, dest: *const c_char, path: *const c_char, iface: *const c_char, method: *const c_char, params: Ptr, reply: *const c_char, flags: c_int, timeout: c_int, cancel: Ptr, cb: Ptr, data: Ptr);
    fn g_dbus_method_invocation_return_value(inv: Ptr, v: Ptr);
    fn g_dbus_method_invocation_return_dbus_error(inv: Ptr, name: *const c_char, msg: *const c_char);
    fn g_bus_watch_name_on_connection(c: Ptr, name: *const c_char, flags: c_int, up: unsafe extern "C" fn(Ptr, *const c_char, *const c_char, Ptr), down: unsafe extern "C" fn(Ptr, *const c_char, Ptr), data: Ptr, free: Option<Notify>) -> c_uint;
}

#[link(name = "gdk_pixbuf-2.0")]
unsafe extern "C" {
    fn gdk_pixbuf_get_width(p: Ptr) -> c_int;
    fn gdk_pixbuf_get_height(p: Ptr) -> c_int;
    fn gdk_pixbuf_get_rowstride(p: Ptr) -> c_int;
    fn gdk_pixbuf_get_n_channels(p: Ptr) -> c_int;
    fn gdk_pixbuf_read_pixels(p: Ptr) -> *const u8;
}

#[link(name = "atk-1.0")]
unsafe extern "C" {
    fn atk_object_set_name(a: Ptr, s: *const c_char);
}

#[link(name = "gtk-3")]
unsafe extern "C" {
    fn gtk_init_check(argc: *mut c_int, argv: Ptr) -> c_int;
    fn gtk_main();
    fn gtk_main_quit();
    fn gtk_window_new(kind: c_int) -> Ptr;
    fn gtk_window_set_title(w: Ptr, s: *const c_char);
    fn gtk_window_set_icon_name(w: Ptr, s: *const c_char);
    fn gtk_window_set_resizable(w: Ptr, on: c_int);
    fn gtk_window_set_default_size(w: Ptr, x: c_int, y: c_int);
    fn gtk_window_set_startup_id(w: Ptr, id: *const c_char);
    fn gtk_window_present(w: Ptr);
    fn gtk_window_add_accel_group(w: Ptr, g: Ptr);
    fn gtk_accel_group_new() -> Ptr;
    fn gtk_widget_add_accelerator(w: Ptr, sig: *const c_char, g: Ptr, key: c_uint, mods: c_uint, flags: c_uint);
    fn gtk_container_add(c: Ptr, w: Ptr);
    fn gtk_container_set_border_width(c: Ptr, n: c_uint);
    fn gtk_box_new(o: c_int, spacing: c_int) -> Ptr;
    fn gtk_box_pack_start(b: Ptr, w: Ptr, expand: c_int, fill: c_int, pad: c_uint);
    fn gtk_grid_new() -> Ptr;
    fn gtk_grid_attach(g: Ptr, w: Ptr, x: c_int, y: c_int, cols: c_int, rows: c_int);
    fn gtk_grid_set_row_spacing(g: Ptr, n: c_uint);
    fn gtk_grid_set_column_spacing(g: Ptr, n: c_uint);
    fn gtk_frame_new(label: *const c_char) -> Ptr;
    fn gtk_label_new(s: *const c_char) -> Ptr;
    fn gtk_label_set_text(l: Ptr, s: *const c_char);
    fn gtk_label_set_markup(l: Ptr, s: *const c_char);
    fn gtk_label_set_xalign(l: Ptr, x: f32);
    fn gtk_label_set_width_chars(l: Ptr, n: c_int);
    fn gtk_label_set_max_width_chars(l: Ptr, n: c_int);
    fn gtk_label_set_ellipsize(l: Ptr, mode: c_int);
    fn gtk_label_set_line_wrap(l: Ptr, on: c_int);
    fn gtk_label_set_selectable(l: Ptr, on: c_int);
    fn gtk_scale_new_with_range(o: c_int, min: c_double, max: c_double, step: c_double) -> Ptr;
    fn gtk_scale_set_draw_value(s: Ptr, on: c_int);
    fn gtk_range_set_increments(r: Ptr, step: c_double, page: c_double);
    fn gtk_range_set_value(r: Ptr, v: c_double);
    fn gtk_range_get_value(r: Ptr) -> c_double;
    fn gtk_spin_button_new_with_range(min: c_double, max: c_double, step: c_double) -> Ptr;
    fn gtk_spin_button_set_digits(s: Ptr, n: c_uint);
    fn gtk_spin_button_set_value(s: Ptr, v: c_double);
    fn gtk_spin_button_get_value(s: Ptr) -> c_double;
    fn gtk_button_new_with_label(s: *const c_char) -> Ptr;
    fn gtk_button_new_from_icon_name(s: *const c_char, size: c_int) -> Ptr;
    fn gtk_button_set_label(b: Ptr, s: *const c_char);
    fn gtk_button_set_image(b: Ptr, img: Ptr);
    fn gtk_button_set_always_show_image(b: Ptr, on: c_int);
    fn gtk_button_set_relief(b: Ptr, r: c_int);
    fn gtk_check_button_new_with_label(s: *const c_char) -> Ptr;
    fn gtk_toggle_button_new() -> Ptr;
    fn gtk_toggle_button_set_active(b: Ptr, on: c_int);
    fn gtk_toggle_button_get_active(b: Ptr) -> c_int;
    fn gtk_image_new_from_icon_name(s: *const c_char, size: c_int) -> Ptr;
    fn gtk_image_set_from_icon_name(i: Ptr, s: *const c_char, size: c_int);
    fn gtk_combo_box_text_new() -> Ptr;
    fn gtk_combo_box_text_append(c: Ptr, id: *const c_char, s: *const c_char);
    fn gtk_combo_box_text_remove_all(c: Ptr);
    fn gtk_combo_box_set_active(c: Ptr, i: c_int);
    fn gtk_combo_box_get_active(c: Ptr) -> c_int;
    fn gtk_scrolled_window_new(h: Ptr, v: Ptr) -> Ptr;
    fn gtk_scrolled_window_set_policy(s: Ptr, h: c_int, v: c_int);
    fn gtk_scrolled_window_set_shadow_type(s: Ptr, t: c_int);
    fn gtk_scrolled_window_set_max_content_height(s: Ptr, n: c_int);
    fn gtk_scrolled_window_set_propagate_natural_height(s: Ptr, on: c_int);
    fn gtk_scrolled_window_set_propagate_natural_width(s: Ptr, on: c_int);
    fn gtk_size_group_new(mode: c_int) -> Ptr;
    fn gtk_size_group_add_widget(g: Ptr, w: Ptr);
    fn gtk_widget_show_all(w: Ptr);
    fn gtk_widget_set_visible(w: Ptr, on: c_int);
    fn gtk_widget_get_visible(w: Ptr) -> c_int;
    fn gtk_widget_set_sensitive(w: Ptr, on: c_int);
    fn gtk_widget_set_size_request(w: Ptr, x: c_int, y: c_int);
    fn gtk_widget_set_hexpand(w: Ptr, on: c_int);
    fn gtk_widget_set_halign(w: Ptr, a: c_int);
    fn gtk_widget_set_valign(w: Ptr, a: c_int);
    fn gtk_widget_set_tooltip_text(w: Ptr, s: *const c_char);
    fn gtk_widget_destroy(w: Ptr);
    fn gtk_widget_get_accessible(w: Ptr) -> Ptr;
    fn gtk_message_dialog_new(parent: Ptr, flags: c_int, kind: c_int, buttons: c_int, fmt: *const c_char, ...) -> Ptr;
    fn gtk_dialog_add_button(d: Ptr, s: *const c_char, id: c_int) -> Ptr;
    fn gtk_dialog_set_default_response(d: Ptr, id: c_int);
    fn gtk_dialog_run(d: Ptr) -> c_int;
    fn gtk_list_store_newv(n: c_int, types: *const usize) -> Ptr;
    fn gtk_list_store_clear(s: Ptr);
    fn gtk_list_store_append(s: Ptr, it: *mut TreeIter);
    fn gtk_list_store_set(s: Ptr, it: *mut TreeIter, ...);
    fn gtk_tree_view_new_with_model(m: Ptr) -> Ptr;
    fn gtk_tree_view_append_column(t: Ptr, c: Ptr) -> c_int;
    fn gtk_tree_view_set_tooltip_column(t: Ptr, c: c_int);
    fn gtk_tree_view_get_selection(t: Ptr) -> Ptr;
    fn gtk_tree_view_column_new() -> Ptr;
    fn gtk_tree_view_column_set_title(c: Ptr, s: *const c_char);
    fn gtk_tree_view_column_set_expand(c: Ptr, on: c_int);
    fn gtk_tree_view_column_set_resizable(c: Ptr, on: c_int);
    fn gtk_tree_view_column_pack_start(c: Ptr, r: Ptr, expand: c_int);
    fn gtk_tree_view_column_add_attribute(c: Ptr, r: Ptr, attr: *const c_char, col: c_int);
    fn gtk_cell_renderer_text_new() -> Ptr;
    fn gtk_tree_selection_set_mode(s: Ptr, m: c_int);
    fn gtk_tree_selection_get_selected_rows(s: Ptr, m: Ptr) -> *mut GList;
    fn gtk_tree_path_get_indices(p: Ptr) -> *const c_int;
    fn gtk_tree_path_free(p: Ptr);
    fn gtk_icon_theme_get_default() -> Ptr;
    fn gtk_icon_theme_has_icon(t: Ptr, s: *const c_char) -> c_int;
    fn gtk_icon_theme_load_icon(t: Ptr, s: *const c_char, size: c_int, flags: c_int, e: *mut *mut GError) -> Ptr;
}

const ICON_BUTTON: c_int = 4;

fn cs(s: &str) -> CString {
    CString::new(s.replace('\0', "")).unwrap_or_default()
}

unsafe fn text(p: *const c_char) -> String {
    if p.is_null() { String::new() } else { unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned() }
}

/// GError'ı alıp serbest bırakır.
unsafe fn take_error(e: *mut GError) -> String {
    if e.is_null() {
        return "bilinmeyen hata".into();
    }
    unsafe {
        let msg = text((*e).message);
        g_error_free(e);
        msg
    }
}

// ------------------------------------------------------------------ ana döngü

/// `id`: .desktop dosyasının adı (Wayland app_id'si), pencere simgesi ve görev çubuğu bununla eşleşir.
pub fn init(id: &str, name: &str) {
    let ok = unsafe {
        g_set_prgname(cs(id).as_ptr());
        g_set_application_name(cs(name).as_ptr());
        gtk_init_check(null_mut(), null_mut()) != 0
    };
    if !ok {
        eprintln!("{id}: ekrana bağlanılamadı (grafik oturumu içinde çalıştır)");
        std::process::exit(1);
    }
}

pub fn run() {
    unsafe { gtk_main() }
}

pub fn quit() {
    unsafe { gtk_main_quit() }
}

unsafe extern "C" fn drop_box<T>(data: Ptr) {
    drop(unsafe { Box::from_raw(data as *mut T) });
}

unsafe extern "C" fn drop_closure<T>(data: Ptr, _closure: Ptr) {
    drop(unsafe { Box::from_raw(data as *mut T) });
}

type Once = Option<Box<dyn FnOnce() + Send>>;

/// İşi ana döngüde çalıştırır; her thread'den çağrılabilir, sıra korunur.
pub fn post(f: impl FnOnce() + Send + 'static) {
    unsafe extern "C" fn call(data: Ptr) -> c_int {
        if let Some(f) = unsafe { &mut *(data as *mut Once) }.take() {
            f();
        }
        0
    }
    let job: Box<Once> = Box::new(Some(Box::new(f)));
    unsafe { g_idle_add_full(0, call, Box::into_raw(job) as Ptr, drop_box::<Once>) };
}

/// `ms` sonra bir kez çalıştırır (ana thread'den çağrılır).
pub fn after(ms: u32, f: impl Fn() + 'static) {
    unsafe extern "C" fn call(data: Ptr) -> c_int {
        unsafe { (*(data as *const Box<dyn Fn()>))() };
        0
    }
    let job: Box<Box<dyn Fn()>> = Box::new(Box::new(f));
    unsafe { g_timeout_add_full(0, ms, call, Box::into_raw(job) as Ptr, drop_box::<Box<dyn Fn()>>) };
}

// ------------------------------------------------------------------- widget'lar

#[derive(Clone, Copy, PartialEq)]
pub struct Obj(Ptr);

type Handler = Box<dyn Fn()>;
type EventHandler = Box<dyn Fn() -> bool>;

impl Obj {
    unsafe fn connect_raw<T>(self, signal: &str, f: Callback, data: T) {
        let data = Box::into_raw(Box::new(data)) as Ptr;
        unsafe { g_signal_connect_data(self.0, cs(signal).as_ptr(), f, data, Some(drop_closure::<T>), 0) };
    }

    /// Ek parametresi olmayan sinyaller: clicked, toggled, changed, value-changed, destroy
    pub fn on(self, signal: &str, f: impl Fn() + 'static) -> Obj {
        unsafe extern "C" fn call(_: Ptr, data: Ptr) {
            unsafe { (*(data as *const Handler))() }
        }
        unsafe {
            let f_ptr = std::mem::transmute::<unsafe extern "C" fn(Ptr, Ptr), Callback>(call);
            self.connect_raw::<Handler>(signal, f_ptr, Box::new(f));
        }
        self
    }

    /// notify::<özellik>
    pub fn on_notify(self, property: &str, f: impl Fn() + 'static) {
        unsafe extern "C" fn call(_: Ptr, _: Ptr, data: Ptr) {
            unsafe { (*(data as *const Handler))() }
        }
        unsafe {
            let f_ptr = std::mem::transmute::<unsafe extern "C" fn(Ptr, Ptr, Ptr), Callback>(call);
            self.connect_raw::<Handler>(&format!("notify::{property}"), f_ptr, Box::new(f));
        }
    }

    /// "*-event" sinyalleri; true dönerse olay burada biter.
    pub fn on_event(self, signal: &str, f: impl Fn() -> bool + 'static) {
        unsafe extern "C" fn call(_: Ptr, _: Ptr, data: Ptr) -> c_int {
            unsafe { (*(data as *const EventHandler))() as c_int }
        }
        unsafe {
            let f_ptr = std::mem::transmute::<unsafe extern "C" fn(Ptr, Ptr, Ptr) -> c_int, Callback>(call);
            self.connect_raw::<EventHandler>(signal, f_ptr, Box::new(f));
        }
    }

    pub fn bool_property(self, name: &str) -> bool {
        let mut v: c_int = 0;
        unsafe { g_object_get(self.0, cs(name).as_ptr(), &mut v as *mut c_int, null_mut::<c_char>()) };
        v != 0
    }

    pub fn add(self, child: Obj) -> Obj {
        unsafe { gtk_container_add(self.0, child.0) };
        self
    }

    pub fn border(self, n: u32) -> Obj {
        unsafe { gtk_container_set_border_width(self.0, n) };
        self
    }

    /// Kutuya ekler; `expand` ise boş yeri doldurur.
    pub fn pack(self, child: Obj, expand: bool) -> Obj {
        unsafe { gtk_box_pack_start(self.0, child.0, expand as c_int, 1, 0) };
        self
    }

    pub fn attach(self, child: Obj, x: i32, y: i32, cols: i32) {
        unsafe { gtk_grid_attach(self.0, child.0, x, y, cols, 1) };
    }

    pub fn show_all(self) {
        unsafe { gtk_widget_show_all(self.0) }
    }

    pub fn show(self, on: bool) {
        unsafe { gtk_widget_set_visible(self.0, on as c_int) }
    }

    pub fn visible(self) -> bool {
        unsafe { gtk_widget_get_visible(self.0) != 0 }
    }

    pub fn enable(self, on: bool) {
        unsafe { gtk_widget_set_sensitive(self.0, on as c_int) }
    }

    pub fn tooltip(self, s: &str) -> Obj {
        let c = cs(s);
        unsafe { gtk_widget_set_tooltip_text(self.0, if s.is_empty() { std::ptr::null() } else { c.as_ptr() }) };
        self
    }

    /// Ekran okuyucunun söyleyeceği ad
    pub fn accessible_name(self, s: &str) -> Obj {
        unsafe { atk_object_set_name(gtk_widget_get_accessible(self.0), cs(s).as_ptr()) };
        self
    }

    pub fn min_width(self, w: i32) -> Obj {
        unsafe { gtk_widget_set_size_request(self.0, w, -1) };
        self
    }

    pub fn hexpand(self) -> Obj {
        unsafe { gtk_widget_set_hexpand(self.0, 1) };
        self
    }

    pub fn center(self) -> Obj {
        unsafe {
            gtk_widget_set_halign(self.0, 3);
            gtk_widget_set_valign(self.0, 3);
        }
        self
    }

    pub fn destroy(self) {
        unsafe { gtk_widget_destroy(self.0) }
    }

    /// Etiket metni
    pub fn text(self, s: &str) {
        unsafe { gtk_label_set_text(self.0, cs(s).as_ptr()) }
    }

    pub fn error_text(self, s: &str) {
        unsafe { gtk_label_set_markup(self.0, cs(&format!("<span foreground=\"#d9534f\">{}</span>", escape(s))).as_ptr()) }
    }

    pub fn bold(self, s: &str) -> Obj {
        unsafe { gtk_label_set_markup(self.0, cs(&format!("<b>{}</b>", escape(s))).as_ptr()) };
        self
    }

    pub fn align(self, x: f32) -> Obj {
        unsafe { gtk_label_set_xalign(self.0, x) };
        self
    }

    pub fn width_chars(self, n: i32) -> Obj {
        unsafe { gtk_label_set_width_chars(self.0, n) };
        self
    }

    /// Uzun metin `n` karakterden sonra "…" ile kesilir.
    pub fn ellipsize(self, n: i32) -> Obj {
        unsafe {
            gtk_label_set_ellipsize(self.0, 3);
            gtk_label_set_max_width_chars(self.0, n);
        }
        self
    }

    pub fn wrap(self, n: i32) -> Obj {
        unsafe {
            gtk_label_set_line_wrap(self.0, 1);
            gtk_label_set_max_width_chars(self.0, n);
        }
        self
    }

    pub fn selectable(self) -> Obj {
        unsafe { gtk_label_set_selectable(self.0, 1) };
        self
    }

    pub fn button_label(self, s: &str) {
        unsafe { gtk_button_set_label(self.0, cs(s).as_ptr()) }
    }

    /// Onay kutusu / basılı kalan düğme
    pub fn set_active(self, on: bool) {
        unsafe { gtk_toggle_button_set_active(self.0, on as c_int) }
    }

    pub fn active(self) -> bool {
        unsafe { gtk_toggle_button_get_active(self.0) != 0 }
    }

    pub fn set_icon(self, name: &str) {
        unsafe { gtk_image_set_from_icon_name(self.0, cs(name).as_ptr(), ICON_BUTTON) }
    }

    pub fn set_scale(self, v: f64) {
        unsafe { gtk_range_set_value(self.0, v) }
    }

    pub fn scale_value(self) -> f64 {
        unsafe { gtk_range_get_value(self.0) }
    }

    pub fn set_spin(self, v: f64) {
        unsafe { gtk_spin_button_set_value(self.0, v) }
    }

    pub fn spin_value(self) -> f64 {
        unsafe { gtk_spin_button_get_value(self.0) }
    }

    /// Klavye kısayolu düğmeyi tıklar (düğme kapalıysa çalışmaz).
    pub fn shortcut(self, window: Obj, key: u32) -> Obj {
        unsafe {
            let group = gtk_accel_group_new();
            gtk_window_add_accel_group(window.0, group);
            gtk_widget_add_accelerator(self.0, cs("clicked").as_ptr(), group, key, 0, 0);
            g_object_unref(group);
        }
        self
    }

    /// Pencereyi öne getirir. `token`: başlatanın verdiği xdg-activation anahtarı; Wayland'de
    /// o olmadan KWin pencereyi öne almaz, sadece görev çubuğunda işaretler.
    pub fn present(self, token: &str) {
        unsafe {
            if !token.is_empty() {
                gtk_window_set_startup_id(self.0, cs(token).as_ptr());
            }
            gtk_window_present(self.0);
        }
    }
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// `size` verilmezse pencere içeriği kadar yer kaplar, içerik değişince kendini ayarlar ve elle
/// büyütülüp küçültülemez.
pub fn window(title: &str, icon: &str, size: Option<(i32, i32)>) -> Obj {
    unsafe {
        let w = gtk_window_new(0);
        gtk_window_set_title(w, cs(title).as_ptr());
        gtk_window_set_icon_name(w, cs(icon).as_ptr());
        match size {
            Some((x, y)) => gtk_window_set_default_size(w, x, y),
            None => gtk_window_set_resizable(w, 0),
        }
        Obj(w)
    }
}

pub fn vbox(spacing: i32) -> Obj {
    Obj(unsafe { gtk_box_new(1, spacing) })
}

pub fn hbox(spacing: i32) -> Obj {
    Obj(unsafe { gtk_box_new(0, spacing) })
}

pub fn grid(rows: u32, cols: u32) -> Obj {
    unsafe {
        let g = gtk_grid_new();
        gtk_grid_set_row_spacing(g, rows);
        gtk_grid_set_column_spacing(g, cols);
        Obj(g)
    }
}

pub fn frame() -> Obj {
    Obj(unsafe { gtk_frame_new(std::ptr::null()) })
}

pub fn label(s: &str) -> Obj {
    Obj(unsafe { gtk_label_new(cs(s).as_ptr()) })
}

pub fn scale(max: f64) -> Obj {
    unsafe {
        let s = gtk_scale_new_with_range(0, 0.0, max, 1.0);
        gtk_scale_set_draw_value(s, 0);
        gtk_range_set_increments(s, 1.0, 5.0);
        Obj(s)
    }
}

pub fn spin(min: f64, max: f64, digits: u32) -> Obj {
    unsafe {
        let s = gtk_spin_button_new_with_range(min, max, 1.0);
        gtk_spin_button_set_digits(s, digits);
        Obj(s)
    }
}

pub fn image(icon: &str) -> Obj {
    Obj(unsafe { gtk_image_new_from_icon_name(cs(icon).as_ptr(), ICON_BUTTON) })
}

pub fn button(s: &str) -> Obj {
    Obj(unsafe { gtk_button_new_with_label(cs(s).as_ptr()) })
}

pub fn icon_text_button(icon: &str, s: &str) -> Obj {
    let b = button(s);
    unsafe {
        gtk_button_set_image(b.0, image(icon).0);
        gtk_button_set_always_show_image(b.0, 1);
    }
    b
}

pub fn icon_button(icon: &str) -> Obj {
    Obj(unsafe { gtk_button_new_from_icon_name(cs(icon).as_ptr(), ICON_BUTTON) })
}

pub fn check(s: &str) -> Obj {
    Obj(unsafe { gtk_check_button_new_with_label(cs(s).as_ptr()) })
}

/// Çerçevesiz, basılı kalan simge düğmesi
pub fn toggle(img: Obj) -> Obj {
    let b = Obj(unsafe { gtk_toggle_button_new() });
    unsafe { gtk_button_set_relief(b.0, 2) };
    b.add(img)
}

/// Dikey kaydırılan alan; `max` verilirse içeriği kadar yer kaplar, en fazla o yüksekliğe büyür.
pub fn scrolled(child: Obj, max: Option<i32>) -> Obj {
    unsafe {
        let s = gtk_scrolled_window_new(null_mut(), null_mut());
        if let Some(h) = max {
            gtk_scrolled_window_set_policy(s, 2, 1);
            gtk_scrolled_window_set_max_content_height(s, h);
            gtk_scrolled_window_set_propagate_natural_height(s, 1);
            gtk_scrolled_window_set_propagate_natural_width(s, 1);
        } else {
            gtk_scrolled_window_set_shadow_type(s, 1);
        }
        Obj(s).add(child)
    }
}

/// Eklenen widget'lar aynı genişlikte olur.
pub struct SizeGroup(Ptr);

impl SizeGroup {
    pub fn horizontal() -> SizeGroup {
        SizeGroup(unsafe { gtk_size_group_new(1) })
    }

    pub fn add(&self, w: Obj) {
        unsafe { gtk_size_group_add_widget(self.0, w.0) }
    }
}

/// Açılır liste: (yazı, değer) çiftleri.
pub struct Combo {
    pub obj: Obj,
    items: std::cell::RefCell<Vec<(String, String)>>,
    updating: std::cell::Cell<bool>,
}

impl Combo {
    pub fn new(on_pick: impl Fn(&str) + 'static) -> std::rc::Rc<Combo> {
        let obj = Obj(unsafe { gtk_combo_box_text_new() }).hexpand();
        let c = std::rc::Rc::new(Combo { obj, items: Default::default(), updating: Default::default() });
        // Üstünden geçerken fare tekerleği seçimi değiştirmesin
        obj.on_event("scroll-event", || true);
        let weak = std::rc::Rc::downgrade(&c);
        obj.on("changed", move || {
            let Some(c) = weak.upgrade().filter(|c| !c.updating.get()) else { return };
            let value = c.value();
            if let Some(v) = value {
                on_pick(&v);
            }
        });
        c
    }

    pub fn value(&self) -> Option<String> {
        let i = unsafe { gtk_combo_box_get_active(self.obj.0) };
        self.items.borrow().get(usize::try_from(i).ok()?).map(|(_, v)| v.clone())
    }

    /// Listeyi ve seçimi `on_pick` çağırmadan günceller; liste açıkken dokunmaz.
    pub fn fill(&self, items: Vec<(String, String)>, current: Option<&str>) {
        if self.obj.bool_property("popup-shown") {
            return;
        }
        self.updating.set(true);
        unsafe {
            if *self.items.borrow() != items {
                gtk_combo_box_text_remove_all(self.obj.0);
                for (s, _) in &items {
                    gtk_combo_box_text_append(self.obj.0, std::ptr::null(), cs(s).as_ptr());
                }
                *self.items.borrow_mut() = items;
            }
            let i = self.items.borrow().iter().position(|(_, v)| Some(v.as_str()) == current);
            gtk_combo_box_set_active(self.obj.0, i.map_or(-1, |i| i as c_int));
        }
        self.updating.set(false);
    }
}

// ----------------------------------------------------------------------- tablo

/// Çoklu seçimli tablo. Satır: sütun yazıları + soluk mu + ipucu.
pub struct Table {
    pub obj: Obj,
    store: Ptr,
    cols: usize,
}

pub struct Column {
    pub title: &'static str,
    pub right: bool,
    pub expand: bool,
}

impl Table {
    pub fn new(columns: &[Column]) -> Table {
        const BOOL: usize = 5 << 2;
        const STRING: usize = 16 << 2;
        let n = columns.len();
        let mut types = vec![STRING; n];
        types.extend([BOOL, STRING]);
        unsafe {
            let store = gtk_list_store_newv(types.len() as c_int, types.as_ptr());
            let view = gtk_tree_view_new_with_model(store);
            for (i, c) in columns.iter().enumerate() {
                let cell = gtk_cell_renderer_text_new();
                let col = gtk_tree_view_column_new();
                if c.right {
                    g_object_set(cell, c"xalign".as_ptr(), 1.0 as c_double, null_mut::<c_char>());
                }
                if c.expand {
                    g_object_set(cell, c"ellipsize".as_ptr(), 3 as c_int, null_mut::<c_char>());
                }
                gtk_tree_view_column_set_title(col, cs(c.title).as_ptr());
                gtk_tree_view_column_set_expand(col, c.expand as c_int);
                gtk_tree_view_column_set_resizable(col, 1);
                gtk_tree_view_column_pack_start(col, cell, 1);
                gtk_tree_view_column_add_attribute(col, cell, c"text".as_ptr(), i as c_int);
                gtk_tree_view_column_add_attribute(col, cell, c"sensitive".as_ptr(), n as c_int);
                gtk_tree_view_append_column(view, col);
            }
            gtk_tree_view_set_tooltip_column(view, n as c_int + 1);
            gtk_tree_selection_set_mode(gtk_tree_view_get_selection(view), 3);
            Table { obj: Obj(view), store, cols: n }
        }
    }

    pub fn on_selection(&self, f: impl Fn() + 'static) {
        Obj(unsafe { gtk_tree_view_get_selection(self.obj.0) }).on("changed", f);
    }

    pub fn clear(&self) {
        unsafe { gtk_list_store_clear(self.store) }
    }

    /// `tip`: düz yazı ipucu (Pango biçimlendirmesi kaçırılır)
    pub fn push(&self, cells: &[&str], faded: bool, tip: Option<&str>) {
        assert_eq!(cells.len(), self.cols);
        let end: c_int = -1;
        let mut it = TreeIter { stamp: 0, data: [null_mut(); 3] };
        unsafe {
            gtk_list_store_append(self.store, &mut it);
            for (i, c) in cells.iter().enumerate() {
                gtk_list_store_set(self.store, &mut it, i as c_int, cs(c).as_ptr(), end);
            }
            gtk_list_store_set(self.store, &mut it, self.cols as c_int, !faded as c_int, end);
            if let Some(t) = tip {
                gtk_list_store_set(self.store, &mut it, self.cols as c_int + 1, cs(&escape(t)).as_ptr(), end);
            }
        }
    }

    pub fn selected(&self) -> Vec<usize> {
        let mut out = Vec::new();
        unsafe {
            let list = gtk_tree_selection_get_selected_rows(gtk_tree_view_get_selection(self.obj.0), null_mut());
            let mut l = list;
            while !l.is_null() {
                out.push(*gtk_tree_path_get_indices((*l).data) as usize);
                l = (*l).next;
            }
            g_list_free_full(list, gtk_tree_path_free);
        }
        out
    }
}

// -------------------------------------------------------------------- pencereler

pub fn warn(parent: Option<Obj>, message: &str) {
    dialog(parent, 1, message, &[("Tamam", 1)], 1);
}

/// `yes` düğmesine basılırsa true; varsayılan düğme Vazgeç'tir.
pub fn confirm(parent: Obj, message: &str, yes: &str) -> bool {
    dialog(Some(parent), 2, message, &[("Vazgeç", 0), (yes, 1)], 0) == 1
}

fn dialog(parent: Option<Obj>, kind: c_int, message: &str, buttons: &[(&str, c_int)], default: c_int) -> c_int {
    unsafe {
        let d = gtk_message_dialog_new(parent.map_or(null_mut(), |p| p.0), 1, kind, 0, c"%s".as_ptr(), cs(message).as_ptr());
        gtk_window_set_title(d, g_get_application_name());
        for (s, id) in buttons {
            gtk_dialog_add_button(d, cs(s).as_ptr(), *id);
        }
        gtk_dialog_set_default_response(d, default);
        let r = gtk_dialog_run(d);
        gtk_widget_destroy(d);
        r
    }
}

/// İlk bulunan simge adı; tema birini içermiyorsa sıradakine düşer.
pub fn pick_icon(names: &[&'static str]) -> &'static str {
    let has = |n: &&&str| unsafe { gtk_icon_theme_has_icon(gtk_icon_theme_get_default(), cs(n).as_ptr()) != 0 };
    names.iter().find(has).or(names.last()).copied().unwrap_or("")
}

/// Simgenin gri ve yarı saydam hâli: (en, boy, ARGB32 büyük uçlu; tepsi protokolünün biçimi)
pub fn faded_icon(name: &str, size: i32) -> Option<(i32, i32, Vec<u8>)> {
    unsafe {
        let mut e = null_mut();
        let p = gtk_icon_theme_load_icon(gtk_icon_theme_get_default(), cs(name).as_ptr(), size, 0, &mut e);
        if p.is_null() {
            take_error(e);
            return None;
        }
        let (w, h) = (gdk_pixbuf_get_width(p), gdk_pixbuf_get_height(p));
        let (stride, ch) = (gdk_pixbuf_get_rowstride(p) as usize, gdk_pixbuf_get_n_channels(p) as usize);
        let px = gdk_pixbuf_read_pixels(p);
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h as usize {
            for x in 0..w as usize {
                let at = |i: usize| *px.add(y * stride + x * ch + i);
                let grey = ((at(0) as u32 * 30 + at(1) as u32 * 59 + at(2) as u32 * 11) / 100) as u8;
                let alpha = if ch == 4 { at(3) } else { 255 };
                out.extend([alpha / 2, grey, grey, grey]);
            }
        }
        g_object_unref(p);
        Some((w, h, out))
    }
}

// ----------------------------------------------------------------------- D-Bus

/// Metni GVariant yazımında tırnaklar.
pub fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            '\n' => out.push_str("\\n"),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// D-Bus değeri. GVariant metin yazımından üretilir, örn. `(uint32 1, "a")`.
pub struct Variant(Ptr);

impl Variant {
    pub fn parse(s: &str) -> Variant {
        let mut e = null_mut();
        let v = unsafe { g_variant_parse(std::ptr::null(), cs(s).as_ptr(), std::ptr::null(), null_mut(), &mut e) };
        // Metinleri uygulama kendisi üretir; hata yazım yanlışıdır
        assert!(!v.is_null(), "GVariant: {}: {s}", unsafe { take_error(e) });
        Variant(v)
    }

    fn is(&self, ty: &CStr) -> bool {
        unsafe { g_variant_is_of_type(self.0, ty.as_ptr()) != 0 }
    }

    /// Demetin / dizinin elemanları
    pub fn children(&self) -> Vec<Variant> {
        if !self.is(c"r") && !self.is(c"a*") {
            return Vec::new();
        }
        (0..unsafe { g_variant_n_children(self.0) }).map(|i| Variant(unsafe { g_variant_get_child_value(self.0, i) })).collect()
    }

    pub fn int(&self) -> Option<i32> {
        self.is(c"i").then(|| unsafe { g_variant_get_int32(self.0) })
    }

    pub fn string(&self) -> Option<String> {
        self.is(c"s").then(|| unsafe { text(g_variant_get_string(self.0, null_mut())) })
    }
}

impl Drop for Variant {
    fn drop(&mut self) {
        unsafe { g_variant_unref(self.0) }
    }
}

/// Dışarıya açılan bir D-Bus nesnesinin davranışı.
pub trait Service {
    /// Yanıt demeti; None: bilinmeyen metot
    fn call(&self, method: &str, args: &[Variant]) -> Option<Variant>;
    fn property(&self, name: &str) -> Option<Variant>;
}

#[derive(Clone, Copy)]
pub struct Bus(Ptr);

type Serve = Box<dyn Service>;
type Watch = Box<dyn Fn(bool)>;

impl Bus {
    pub fn session() -> Result<Bus, String> {
        let mut e = null_mut();
        let c = unsafe { g_bus_get_sync(2, null_mut(), &mut e) };
        if c.is_null() { Err(unsafe { take_error(e) }) } else { Ok(Bus(c)) }
    }

    pub fn name(self) -> String {
        unsafe { text(g_dbus_connection_get_unique_name(self.0)) }
    }

    pub fn export(self, path: &str, iface: &str, xml: &str, service: impl Service + 'static) -> Result<(), String> {
        unsafe extern "C" fn method(_: Ptr, _: *const c_char, _: *const c_char, _: *const c_char, name: *const c_char, args: Ptr, inv: Ptr, data: Ptr) {
            unsafe {
                let args: Vec<Variant> = (0..g_variant_n_children(args)).map(|i| Variant(g_variant_get_child_value(args, i))).collect();
                match (*(data as *const Serve)).call(&text(name), &args) {
                    Some(v) => g_dbus_method_invocation_return_value(inv, v.0),
                    None => g_dbus_method_invocation_return_dbus_error(
                        inv, c"org.freedesktop.DBus.Error.UnknownMethod".as_ptr(), c"yok".as_ptr()),
                }
            }
        }
        unsafe extern "C" fn property(_: Ptr, _: *const c_char, _: *const c_char, _: *const c_char, name: *const c_char, e: *mut *mut GError, data: Ptr) -> Ptr {
            unsafe {
                if let Some(v) = (*(data as *const Serve)).property(&text(name)) {
                    let p = v.0;
                    std::mem::forget(v); // referansı GDBus devralır
                    return p;
                }
                if !e.is_null() {
                    *e = g_error_new_literal(g_quark_from_static_string(c"dotfiles".as_ptr()), 0, c"yok".as_ptr());
                }
                null_mut()
            }
        }
        static VTABLE: std::sync::OnceLock<VTableBox> = std::sync::OnceLock::new();
        struct VTableBox(InterfaceVTable);
        unsafe impl Send for VTableBox {}
        unsafe impl Sync for VTableBox {}
        let vt = VTABLE.get_or_init(|| VTableBox(InterfaceVTable {
            method_call: method, get_property: property, set_property: null_mut(), padding: [null_mut(); 8],
        }));
        unsafe {
            let mut e = null_mut();
            let node = g_dbus_node_info_new_for_xml(cs(xml).as_ptr(), &mut e);
            if node.is_null() {
                return Err(take_error(e));
            }
            let info = g_dbus_node_info_lookup_interface(node, cs(iface).as_ptr());
            assert!(!info.is_null(), "XML'de {iface} yok");
            let data: Box<Serve> = Box::new(Box::new(service));
            let id = g_dbus_connection_register_object(
                self.0, cs(path).as_ptr(), info, &vt.0, Box::into_raw(data) as Ptr, Some(drop_box::<Serve>), &mut e);
            if id == 0 { Err(take_error(e)) } else { Ok(()) }
        }
    }

    pub fn emit(self, path: &str, iface: &str, signal: &str, args: Option<Variant>) {
        unsafe {
            g_dbus_connection_emit_signal(
                self.0, std::ptr::null(), cs(path).as_ptr(), cs(iface).as_ptr(), cs(signal).as_ptr(),
                args.as_ref().map_or(null_mut(), |v| v.0), null_mut());
        }
    }

    /// Yanıtı beklemeden çağırır.
    pub fn send(self, dest: &str, path: &str, iface: &str, method: &str, args: Variant) {
        unsafe {
            g_dbus_connection_call(
                self.0, cs(dest).as_ptr(), cs(path).as_ptr(), cs(iface).as_ptr(), cs(method).as_ptr(), args.0,
                std::ptr::null(), 0, -1, null_mut(), null_mut(), null_mut());
        }
    }

    /// Hizmet ortaya çıkınca / kaybolunca haber verir; ilk durumu da bildirir.
    pub fn watch(self, name: &str, f: impl Fn(bool) + 'static) {
        unsafe extern "C" fn up(_: Ptr, _: *const c_char, _: *const c_char, data: Ptr) {
            unsafe { (*(data as *const Watch))(true) }
        }
        unsafe extern "C" fn down(_: Ptr, _: *const c_char, data: Ptr) {
            unsafe { (*(data as *const Watch))(false) }
        }
        let data: Box<Watch> = Box::new(Box::new(f));
        unsafe {
            g_bus_watch_name_on_connection(self.0, cs(name).as_ptr(), 0, up, down, Box::into_raw(data) as Ptr, Some(drop_box::<Watch>));
        }
    }
}
