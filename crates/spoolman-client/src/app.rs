use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;

use crate::{
    pages::{
        filament::{FilamentCreate, FilamentEdit, FilamentList, FilamentShow},
        help::HelpPage,
        location::LocationList,
        settings::SettingsPage,
        spool::{SpoolCreate, SpoolEdit, SpoolList, SpoolShow},
        statistics::StatisticsPage,
    },
    state::{ColorAlgorithm, ColorDistanceAlgorithm, ColorThresholds, CurrencySymbol, DateFormat, DefaultView, DiameterSettings, TimeFormat, ViewMode},
    utils::color::default_threshold_for,
};

#[component]
pub fn App() -> impl IntoView {
    // Provide dark-mode signal globally.
    let dark = RwSignal::new(load_dark_mode());
    provide_context(dark);

    // Provide diameter settings globally (defaults: uniform=true, 1.75 mm).
    let diam_uniform = RwSignal::new(true);
    let diam_default = RwSignal::new(1.75f64);
    provide_context(DiameterSettings {
        uniform: diam_uniform,
        default_mm: diam_default,
    });

    // Provide currency symbol globally (default: "€").
    let currency_sym = RwSignal::new("€".to_string());
    provide_context(CurrencySymbol(currency_sym));

    // Provide date/time format settings globally (defaults: medium / none).
    let date_fmt = RwSignal::new("medium".to_string());
    let time_fmt = RwSignal::new("none".to_string());
    provide_context(DateFormat(date_fmt));
    provide_context(TimeFormat(time_fmt));

    // Provide color distance algorithm globally (default: DIN99d).
    let color_algo = RwSignal::new(ColorAlgorithm::Din99d);
    provide_context(ColorDistanceAlgorithm(color_algo));

    // Provide color search thresholds globally (defaults from hardcoded table).
    let thresholds = ColorThresholds {
        ciede2000_same:     RwSignal::new(default_threshold_for("same",     ColorAlgorithm::Ciede2000)),
        ciede2000_close:    RwSignal::new(default_threshold_for("close",    ColorAlgorithm::Ciede2000)),
        ciede2000_ballpark: RwSignal::new(default_threshold_for("ballpark", ColorAlgorithm::Ciede2000)),
        oklab_same:         RwSignal::new(default_threshold_for("same",     ColorAlgorithm::OkLab)),
        oklab_close:        RwSignal::new(default_threshold_for("close",    ColorAlgorithm::OkLab)),
        oklab_ballpark:     RwSignal::new(default_threshold_for("ballpark", ColorAlgorithm::OkLab)),
        din99d_same:        RwSignal::new(default_threshold_for("same",     ColorAlgorithm::Din99d)),
        din99d_close:       RwSignal::new(default_threshold_for("close",    ColorAlgorithm::Din99d)),
        din99d_ballpark:    RwSignal::new(default_threshold_for("ballpark", ColorAlgorithm::Din99d)),
    };
    provide_context(thresholds);

    // Provide the default-view setting globally (resolved once settings load).
    let default_view_signal = RwSignal::new(Option::<ViewMode>::None);
    provide_context(DefaultView(default_view_signal));

    // Fetch persisted settings and update the diameter + currency signals.
    let settings_res = LocalResource::new(|| async { crate::api::fetch_settings().await });
    Effect::new(move |_| {
        if let Some(Ok(s)) = settings_res.get() {
            diam_uniform.set(
                s.get("uniform_diameter")
                    .map(|v| v == "true")
                    .unwrap_or(true),
            );
            diam_default.set(
                s.get("default_diameter")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(1.75),
            );
            if let Some(sym) = s.get("currency_symbol") {
                currency_sym.set(sym.clone());
            }
            date_fmt.set(
                s.get("date_format")
                    .filter(|v| !v.is_empty())
                    .cloned()
                    .unwrap_or_else(|| "medium".to_string()),
            );
            time_fmt.set(
                s.get("time_format")
                    .filter(|v| !v.is_empty())
                    .cloned()
                    .unwrap_or_else(|| "none".to_string()),
            );
            color_algo.set(match s.get("color_distance_algorithm").map(String::as_str) {
                Some("oklab") => ColorAlgorithm::OkLab,
                Some("ciede2000") => ColorAlgorithm::Ciede2000,
                _ => ColorAlgorithm::Din99d,
            });
            // Load persisted threshold overrides (fall back to hardcoded default
            // when a key is absent).
            let load_thresh = |key: &str, level: &str, algo: ColorAlgorithm| -> f32 {
                s.get(key)
                    .and_then(|v| v.parse().ok())
                    .unwrap_or_else(|| default_threshold_for(level, algo))
            };
            thresholds.ciede2000_same.set(load_thresh("color_threshold_ciede2000_same",     "same",     ColorAlgorithm::Ciede2000));
            thresholds.ciede2000_close.set(load_thresh("color_threshold_ciede2000_close",   "close",    ColorAlgorithm::Ciede2000));
            thresholds.ciede2000_ballpark.set(load_thresh("color_threshold_ciede2000_ballpark", "ballpark", ColorAlgorithm::Ciede2000));
            thresholds.oklab_same.set(load_thresh("color_threshold_oklab_same",             "same",     ColorAlgorithm::OkLab));
            thresholds.oklab_close.set(load_thresh("color_threshold_oklab_close",           "close",    ColorAlgorithm::OkLab));
            thresholds.oklab_ballpark.set(load_thresh("color_threshold_oklab_ballpark",     "ballpark", ColorAlgorithm::OkLab));
            thresholds.din99d_same.set(load_thresh("color_threshold_din99d_same",           "same",     ColorAlgorithm::Din99d));
            thresholds.din99d_close.set(load_thresh("color_threshold_din99d_close",         "close",    ColorAlgorithm::Din99d));
            thresholds.din99d_ballpark.set(load_thresh("color_threshold_din99d_ballpark",   "ballpark", ColorAlgorithm::Din99d));
            default_view_signal.set(Some(match s.get("default_view").map(String::as_str) {
                Some("color") => ViewMode::Color,
                _ => ViewMode::Spool,
            }));
        }
    });

    view! {
        <Router>
            <crate::components::layout::Layout>
                <Routes fallback=|| view! { <p>"404 Not Found"</p> }>
                    <Route path=path!("/")                   view=RootView />
                    <Route path=path!("/spools")             view=|| view! { <SpoolList mode=ViewMode::Spool /> } />
                    <Route path=path!("/spools/new")         view=SpoolCreate />
                    <Route path=path!("/spools/:id")         view=SpoolShow />
                    <Route path=path!("/spools/:id/edit")    view=SpoolEdit />
                    <Route path=path!("/colors")             view=|| view! { <SpoolList mode=ViewMode::Color /> } />
                    <Route path=path!("/filaments")          view=FilamentList />
                    <Route path=path!("/filaments/new")      view=FilamentCreate />
                    <Route path=path!("/filaments/:id")      view=FilamentShow />
                    <Route path=path!("/filaments/:id/edit") view=FilamentEdit />
                    <Route path=path!("/locations")          view=LocationList />
                    <Route path=path!("/statistics")         view=StatisticsPage />
                    <Route path=path!("/settings")           view=SettingsPage />
                    <Route path=path!("/help")               view=HelpPage />
                </Routes>
            </crate::components::layout::Layout>
        </Router>
    }
}

/// The `/` route: renders the view named by `default_view` once it resolves
/// from the settings resource, so a fresh load never flashes the table
/// before swapping to the grid (or vice versa).
#[component]
fn RootView() -> impl IntoView {
    let dv = use_context::<DefaultView>().expect("DefaultView provided by App");
    move || match dv.0.get() {
        None => view! { <p>"Loading…"</p> }.into_any(),
        Some(ViewMode::Spool) => view! { <SpoolList mode=ViewMode::Spool /> }.into_any(),
        Some(ViewMode::Color) => view! { <SpoolList mode=ViewMode::Color /> }.into_any(),
    }
}

fn load_dark_mode() -> bool {
    use web_sys::window;
    window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("dark_mode").ok().flatten())
        .map(|v| v == "true")
        .unwrap_or(false)
}
