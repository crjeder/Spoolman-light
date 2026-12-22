use std::collections::BTreeMap;

use leptos::prelude::*;
use spoolman_types::responses::{summarize, SpoolResponse};

use crate::{api, format, state::currency_symbol};

#[component]
pub fn StatisticsPage() -> impl IntoView {
    let spools = LocalResource::new(|| async { api::list_spools(true, None).await });
    let archived = RwSignal::new(false);
    let cur_sym = currency_symbol();

    let row = move |label: String, items: &[SpoolResponse]| {
        let (rem, ppg) = summarize(items);
        view! {
            <tr>
                <td>{label}</td>
                <td class="num">{format::format_weight(rem)}</td>
                <td class="num">{ppg
                    .map(|p| format::format_currency(p as f64, &cur_sym.0.get()))
                    .unwrap_or_else(|| "—".into())}</td>
            </tr>
        }
    };
    let toggle = move |label: &'static str, value: bool| {
        view! {
            <button type="button"
                class=move || if archived.get() == value { "btn btn-primary" } else { "btn" }
                aria-pressed=move || (archived.get() == value).to_string()
                on:click=move |_| archived.set(value)
            >{label}</button>
        }
    };

    view! {
        <div class="page statistics">
            <div class="page-header">
                <h1>"Statistics"</h1>
                <div class="page-actions">
                    {toggle("Current", false)}
                    {toggle("Archived", true)}
                </div>
            </div>
            <Suspense fallback=|| view! { <p>"Loading…"</p> }>
                {move || spools.get().map(|res| match res {
                    Err(e) => view! { <p>{e.to_string()}</p> }.into_any(),
                    Ok(all) => {
                        let items: Vec<SpoolResponse> = all.into_iter()
                            .filter(|s| s.spool.archived == archived.get())
                            .collect();
                        let mut by_material: BTreeMap<String, Vec<SpoolResponse>> = BTreeMap::new();
                        for s in &items {
                            let material = s.filament.material.as_ref()
                                .map_or("Unknown", |m| m.abbreviation());
                            by_material.entry(material.to_string()).or_default().push(s.clone());
                        }
                        view! {
                            <table class="data-table">
                                <thead>
                                    <tr>
                                        <th>"Material"</th>
                                        <th class="num">"Remaining (g)"</th>
                                        <th class="num">"Price/kg"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {by_material.into_iter().map(|(m, v)| row(m, &v)).collect_view()}
                                </tbody>
                                <tfoot>{row("All".to_string(), &items)}</tfoot>
                            </table>
                        }.into_any()
                    }
                })}
            </Suspense>
        </div>
    }
}
