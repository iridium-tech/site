use axum::response::Html;
use maud::{DOCTYPE, Markup, PreEscaped, html};

use crate::assets;

use super::{components::footer, theme_toggle};

const PAGE_SWAP: &str = "outerHTML show:none scroll:top scrollTarget:window";
const NAV_LINK: &str = "inline-flex h-9 items-center gap-2 rounded-md px-2 text-sm font-medium text-muted-foreground transition-colors hover:bg-accent hover:text-accent-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none sm:px-3";

pub struct PageMetadata<'a> {
    pub page_title: Option<&'a str>,
    pub description: &'a str,
}

pub fn page(metadata: PageMetadata<'_>, content: Markup) -> Html<String> {
    let document = html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                meta name="description" content=(metadata.description);
                script { (PreEscaped("(function(){var theme=localStorage.getItem('theme')||'system';var dark=theme==='dark'||(theme==='system'&&matchMedia('(prefers-color-scheme: dark)').matches);document.documentElement.classList.toggle('dark',dark);document.documentElement.style.colorScheme=dark?'dark':'light';document.documentElement.dataset.theme=theme})()")) }
                title {
                    @if let Some(title) = metadata.page_title {
                        (title) " | "
                    }
                    "Iridium"
                }
                link rel="apple-touch-icon" sizes="180x180" href=(assets::APPLE_TOUCH_ICON);
                link rel="icon" type="image/png" sizes="32x32" href=(assets::FAVICON_32);
                link rel="icon" type="image/png" sizes="16x16" href=(assets::FAVICON_16);
                link rel="icon" href=(assets::FAVICON_ICO);
                link rel="manifest" href=(assets::FAVICON_MANIFEST);
                link rel="preconnect" href="https://fonts.googleapis.com";
                link rel="preconnect" href="https://fonts.gstatic.com" crossorigin;
                link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Recursive:CASL,MONO,slnt,wght@0,0,0,300..1000;0,1,0,300..1000;1,0,0,300..1000;1,1,0,300..1000&display=swap";
                link rel="stylesheet" href=(assets::SITE_CSS) data-site-stylesheet data-source=(assets::SITE_CSS);
            }
            body hx-boost:inherited="true" hx-target:inherited="main" hx-select:inherited="main" hx-swap:inherited=(PAGE_SWAP) hx-status:404:inherited=(format!("swap:'{PAGE_SWAP}'")) hx-status:4xx:inherited="swap:none push:false" hx-status:5xx:inherited="swap:none push:false" class="min-h-screen pt-20 antialiased sm:pt-24" {
                header class="fixed inset-x-0 top-0 z-50" {
                    div class="pt-3 sm:pt-4 page-shell" {
                        nav class="flex items-center gap-1 rounded-lg border bg-background/90 p-1 shadow-sm backdrop-blur" aria-label="Main navigation" {
                            a class=(NAV_LINK) href="/" {
                                img class="size-7" src=(assets::IRIDIUM_LOGO) alt="" width="28" height="28";
                                "Iridium"
                            }
                            div class="ml-auto flex items-center gap-1" {
                                a class=(NAV_LINK) href="/work" { "Work" }
                                a class=(NAV_LINK) href="/articles" { "Articles" }
                                (theme_toggle())
                            }
                        }
                    }
                }
                main hx-history-elt class="py-10 sm:py-16 page-shell" { (content) }
                footer class="page-shell" {
                    (footer())
                }
                script src=(assets::ANIME_JS) defer {};
                script src=(assets::HTMX_JS) defer {};
                script src=(assets::SITE_JS) defer {};
                @if cfg!(feature = "dev") {
                    script src="/static/js/dev.js" defer {};
                }
            }
        }
    };

    Html(document.into_string())
}
