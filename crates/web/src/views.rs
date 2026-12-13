use maud::{DOCTYPE, Markup, html};

pub fn home() -> Markup {
    html! {
        (DOCTYPE)
        html lang="fa" dir="rtl" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                meta name="description" content="ترجمه فارسی کتاب زبان برنامه‌نویسی Rust";
                title { "کتاب Rust به فارسی" }
                link rel="stylesheet" href="/static/css/app.css";
            }
            body {
                main {
                    h1 { "کتاب Rust به فارسی" }
                }
            }
        }
    }
}
