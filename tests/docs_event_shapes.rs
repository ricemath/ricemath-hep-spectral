//! Given the event shape example of docs/pages/functions.md, when the Rust functions run on the same
//! momenta, then the printed lines equal the text block of the page; the page names every function.
use ricemath_hep_spectral::{event_isotropy_work_len, sphericity, thrust};

#[test]
fn the_event_shape_example_of_the_page_is_what_the_library_gives() {
    let page = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/pages/functions.md"
    ))
    .unwrap();
    let marker = "<!-- expected output of the event shape example -->\n```text\n";
    let start = page.find(marker).unwrap() + marker.len();
    let block = &page[start..start + page[start..].find("```").unwrap()];
    let moms = [[0.0_f64, 0.0, 45.0], [0.0, 0.0, -45.0]];
    let got = format!(
        "thrust = {:?}\nsphericity = {:?}\nevent_isotropy_work_len(2) = {}\n",
        thrust(&moms).unwrap().thrust,
        sphericity(&moms).unwrap().sphericity,
        event_isotropy_work_len(2)
    );
    assert_eq!(block, got);
    for name in [
        "thrust",
        "sphericity",
        "linear_tensor",
        "event_isotropy",
        "event_isotropy_work_len",
    ] {
        assert!(page.contains(&format!("### {name}")), "{name}");
    }
}
