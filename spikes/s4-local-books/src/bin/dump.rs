fn main() {
    let p = std::env::args().nth(1).expect("path");
    match s4_local_books::open_epub(std::path::Path::new(&p)) {
        Ok(b) => println!(
            "title={:?} author={:?}\ntoc={:?}\nspine={:?}\ncover={:?}\ntext=<<<{}>>>",
            b.title, b.author, b.toc, b.spine_hrefs, b.cover, b.text
        ),
        Err(e) => println!("ERR {} {}", e.code, e.message),
    }
}
