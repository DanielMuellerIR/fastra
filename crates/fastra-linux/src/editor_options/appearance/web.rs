use super::*;
use crate::web::ViewExt as _;
fn apply(view: &crate::web::View) {
    let dark = super::dark(&gtk::prelude::WidgetExt::settings(view));
    let (fg, bg, control, secondary, border, link, mark) = if dark {
        (
            "#f2f2f2", "#171717", "#333333", "#aaaaaa", "#484848", "#8bb7f2", "#665200",
        )
    } else {
        (
            "#363636", "#ffffff", "#ececec", "#737373", "#d7d7d7", "#3f69a8", "#ffee9a",
        )
    };
    let palette = serde_json::json!({"fg":fg,"bg":bg,"control":control,"secondary":secondary,"border":border,"link":link,"mark":mark});
    let script = format!(
        r#"(async()=>{{
        const dark={dark},palette={palette},root=document.documentElement;if(!root)return;
        for(const [key,value] of Object.entries(palette))root.style.setProperty('--'+key,value);
        root.dataset.dark=String(dark);root.style.colorScheme=dark?'dark':'light';
        let sheet=document.getElementById('fastra-appearance-style');
        if(!sheet){{sheet=document.createElement('style');sheet.id='fastra-appearance-style';document.head.append(sheet);}}
        sheet.textContent='html,body{{color:var(--fg);background:var(--bg)}}mark{{background:var(--mark)!important;color:inherit}}';
        await window.fastraPreviewTheme?.(dark);
        const visual=document.getElementById('fastra-visual');if(visual)await window.fastraUpdateMarkdownTheme?.(visual,dark);
        window.fastraAppearanceApplied=dark;
    }})()"#
    );
    view.set_color_scheme(dark);
    view.set_web_background(&if dark {
        gtk::gdk::RGBA::new(23. / 255., 23. / 255., 23. / 255., 1.)
    } else {
        gtk::gdk::RGBA::WHITE
    });
    view.evaluate(&script);
}
pub(crate) fn install(view: &crate::web::View) {
    let weak = view.downgrade();
    super::watch(move || {
        let Some(view) = weak.upgrade() else {
            return false;
        };
        apply(&view);
        true
    });
    view.connect_document_loaded(apply);
    apply(view);
}

#[cfg(test)]
mod tests {
    #[test]
    fn markdown_sets_explicit_light_and_dark_color_schemes() {
        let css = include_str!("../../../../../linux/resources/markdown.css");
        assert!(css.contains(":root{color-scheme:light}"));
        assert!(css.contains(r#":root[data-dark="true"]{color-scheme:dark}"#));
        assert!(!css.contains("color-scheme:light dark"));
    }
}
