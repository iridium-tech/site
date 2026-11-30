use maud::{Markup, html};

use super::{arrow_up_right, github_logo, linkedin_logo};

const FOOTER_LINK: &str = "inline-flex h-9 items-center justify-center gap-2 whitespace-nowrap rounded-md bg-background px-4 text-sm font-medium underline-offset-3 transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring hover:bg-accent/80 hover:text-accent-foreground hover:underline";

pub fn footer() -> Markup {
    html! {
        div class="mb-16 rounded-lg border p-2 shadow-sm backdrop-blur" {
            div class="flex flex-col gap-6 sm:flex-row sm:items-end sm:justify-between" {
                div class="max-w-sm px-2" {
                    a class="text-base font-semibold tracking-tight" href="/" { "Iridium" }
                    div class="text-sm leading-6 text-muted-foreground" {
                        p { "Researching the future of performance." }
                        p { "Copyright (c) 2026 Iridium. All Rights Reserved." }
                    }
                }
                div class="flex flex-col items-start gap-4 sm:items-end" {
                    nav class="flex gap-4 text-sm font-medium" aria-label="Footer navigation" {
                        a class=(FOOTER_LINK) href="/" { "Home" }
                    }
                    a class=(FOOTER_LINK) href="https://www.linkedin.com/company/iridium-tech" target="_blank" rel="noreferrer" {
                        (linkedin_logo("size-5"))
                        span { "LinkedIn" }
                        (arrow_up_right("size-4"))
                    }
                    a class=(FOOTER_LINK) href="https://www.github.com/and-rs/iridium" target="_blank" rel="noreferrer" {
                        (github_logo("size-5"))
                        span { "GitHub" }
                        (arrow_up_right("size-4"))
                    }
                }
            }
        }
    }
}
