use leptos::prelude::*;

fn main() {
    leptos::mount::mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    view! {
        <main>
            <h1>{unipath_core::PRODUCT_NAME}</h1>
            <p>"Find the routes that fit your Z-score, district and budget."</p>
        </main>
    }
}
