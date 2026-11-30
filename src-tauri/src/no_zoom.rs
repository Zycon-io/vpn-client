//! Niente zoom con il pinch del touchpad su Linux (WebKitGTK, GTK3).
//!
//! La guardia comune a tutte le piattaforme sta nella UI (`src/noZoom.ts`) e
//! basta dove il pinch arriva alla pagina come evento annullabile. In
//! WebKitGTK no: il pinch lo riconosce un `GtkGestureZoom` del processo UI
//! (`webkitWebViewBaseConstructed`, WebKitWebViewBase.cpp) che chiama
//! direttamente `ViewGestureController::setMagnification` → `scalePage`,
//! senza passare dalla pagina. WebKit tiene quel gesto sul widget con la
//! chiave `wk-view-zoom-gesture`: lo si mette in `GTK_PHASE_NONE`, cioè non
//! riceve più eventi (documentazione di `gtk_event_controller_set_propagation_phase`).
//! Per riabilitare il pinch basta togliere la chiamata in `lib.rs`.

use gtk::glib::object::{Cast, ObjectType};
use gtk::glib::translate::FromGlibPtrNone;
use gtk::prelude::EventControllerExt;
use tauri::{Manager, Runtime};

/// Chiave con cui WebKitGTK salva il proprio `GtkGestureZoom` sulla vista.
const ZOOM_GESTURE_KEY: &std::ffi::CStr = c"wk-view-zoom-gesture";

/// Spegne il pinch sulla finestra principale; se manca non fa nulla.
pub fn lock<R: Runtime, M: Manager<R>>(app: &M) -> tauri::Result<()> {
    match app.get_webview_window("main") {
        Some(w) => w.with_webview(|wv| {
            disable_pinch(wv.inner().upcast_ref());
        }),
        None => Ok(()),
    }
}

/// Mette il gesto di zoom di WebKit in `GTK_PHASE_NONE`. Vero se l'ha trovato.
pub fn disable_pinch(view: &gtk::Widget) -> bool {
    // SAFETY: `view` è un GObject vivo; la chiave, se presente, contiene il
    // gesto che WebKit vi ha messo con `g_object_set_data_full`, posseduto
    // dalla vista. Lo si prende con un riferimento in più e se ne verifica il
    // tipo prima di usarlo.
    let gesture = unsafe {
        let ptr = gtk::glib::gobject_ffi::g_object_get_data(
            view.as_ptr().cast(),
            ZOOM_GESTURE_KEY.as_ptr(),
        );
        if ptr.is_null() {
            return false;
        }
        gtk::glib::Object::from_glib_none(ptr.cast::<gtk::glib::gobject_ffi::GObject>())
    };
    match gesture.downcast::<gtk::GestureZoom>() {
        Ok(zoom) => {
            zoom.set_propagation_phase(gtk::PropagationPhase::None);
            true
        }
        Err(_) => false,
    }
}
