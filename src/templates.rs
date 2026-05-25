use maud::{Markup, html};

pub fn layout(title: &str, content: Markup) -> Markup {
    html! {
        (maud::DOCTYPE)
        html {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (title) }
                link rel="stylesheet" href="/assets/tachyons.css";
                link rel="stylesheet" href="/assets/quill.snow.css";
            }
            body .bg-near-white.dark-gray.serif.f3.mw6.mw7-l.center.pa5.lh-copy {
                (content)
            }
            script src="/assets/quill.js" {}
            script src="/assets/fixi.js" {}
            script src="/assets/moxi.js" {}
        }
    }
}
