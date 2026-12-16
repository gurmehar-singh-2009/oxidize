use leptos::prelude::*;
use leptos_meta::{provide_meta_context, Meta, MetaTags, Stylesheet, Title};
use leptos_router::{
    components::{Route, Router, Routes},
    StaticSegment,
};

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <meta name="theme-color" content="#11161d"/>
                <AutoReload options=options.clone() />
                <HydrationScripts options/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();

    view! {
        // injects a stylesheet into the document <head>
        // id=leptos means cargo-leptos will hot-reload this stylesheet
        <Stylesheet id="leptos" href="/pkg/site.css"/>
        <Title text="Oxidize"/>
        <Meta
            name="description"
            content=""
        />

        <Router>
            <Routes fallback=|| "Page not found.".into_view()>
                <Route path=StaticSegment("") view=HomePage/>
            </Routes>
        </Router>
    }
}

/// Renders the home page.
#[component]
fn HomePage() -> impl IntoView {
    view! {
        <div class="page">
            <header class="site-nav" inner_html=include_str!("html/nav.html")/>

            <main id="top">
                <section class="hero" inner_html=include_str!("html/hero.html")/>
                <section id="deal" class="section" inner_html=include_str!("html/deal.html")/>
                <section id="swag" class="section" inner_html=include_str!("html/swag.html")/>
                <section id="tshirt" class="section bonus" inner_html=include_str!("html/tshirt.html")/>
                <section id="shop" class="section shop-section" inner_html=include_str!("html/shop.html")/>
                <section class="section ferris-showcase" inner_html=include_str!("html/ferris-flag.html")/>
            </main>

            <footer class="site-footer" inner_html=include_str!("html/footer.html")/>
        </div>
    }
}
