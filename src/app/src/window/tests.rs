//! The list of pages with the largest letters.

use super::*;

/// Called from the one test that has the screen.
pub fn every_name_in_the_list_is_whole() {
    let settings = gtk::Settings::default().expect("a screen");
    let usual = settings.gtk_xft_dpi();
    // "Largest" is 1.5 times 96 points, in parts of 1024.
    settings.set_gtk_xft_dpi(147_456);
    let list = gtk::ListBox::builder().css_classes(["pages"]).build();
    ready().for_each(|page| list.append(&list_row(page)));
    let scroller = scroller();
    scroller.set_child(Some(&list));
    let window = gtk::Window::builder()
        .child(&scroller)
        .css_classes(["beonux"]);
    let window = window.default_width(LIST - 26).default_height(600).build();
    window.set_visible(true);
    while list.width() == 0 {
        glib::MainContext::default().iteration(true);
    }
    let rows = (0..).map_while(|at| list.row_at_index(at));
    let names = rows.filter_map(|row| row.child()?.last_child()?.downcast::<gtk::Label>().ok());
    let cut = names.filter(|name| name.layout().is_ellipsized());
    let cut: Vec<_> = cut.map(|name| name.text()).collect();
    window.destroy();
    settings.set_gtk_xft_dpi(usual);
    assert_eq!(cut, [""; 0], "a part of these names is missing");
}
