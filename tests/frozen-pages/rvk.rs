// Contract rvk C3..C5 as a byte map between page generations (`.agent/archive/migrations/rvk-repin.py`
// applies the forward map to the committed goldens): a records cell breaks a long run of characters,
// the sentence on linked versions, a record section's id + the link to it.
const SITES: [(&str, &str); 4] = [
    (
        "table.records { table-layout: fixed; }",
        "table.records { table-layout: fixed; overflow-wrap: anywhere; }",
    ),
    (
        "<p>Each version links to the stored version of the text that the reviewer read.</p>",
        "<p>A version that is a link opens the stored version of the text that the reviewer read.</p>",
    ),
    ("<section id=\"", "<section id=\"record-"),
    ("records.html#", "records.html#record-"),
];

/// `forward`: pre-rvk page bytes → rvk page bytes; else back. A page of the generation it comes from
/// holds no site of the other one.
pub fn map(page: &str, forward: bool) -> String {
    SITES.iter().fold(page.to_owned(), |page, &(old, new)| {
        if forward {
            assert!(!page.contains(new), "rvk: {new:?} before its generation");
            page.replace(old, new)
        } else {
            let bare = page.matches(old).count();
            let inside = page.matches(new).count() * new.matches(old).count();
            assert_eq!(bare, inside, "rvk: {old:?} after its generation");
            page.replace(new, old)
        }
    })
}
