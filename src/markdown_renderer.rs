enum TextShapeAction {
    Bold,
    Italic,
    Strike,
    Underline,
    Code(String), // the amount of backtick ex. ``this code needs backtick ` !!  ``
}
enum HtmlAction {
    Unknown,
    Header(TextShapeAction, u8), // u8 is the header size like h1, h2, etc
    Paragraph(TextShapeAction),
    UnorderedLists(TextShapeAction, u8), // u8 is the layer of how deep they are
    OrderedLists(TextShapeAction, u8) // u8 is the current number
    
}

fn find_keyword(keyword: &str, cache_words: &str, current_action: &HtmlAction) -> bool {
    let mut cache = String::from(cache_words);
    
    true // please fix this
}

pub fn convert_inner_html(input: String) -> Result<String, String> {
    let mut result = String::new();
    let mut cache_word = String::new();
    let mut current_action: HtmlAction = HtmlAction::Unknown;
    for v in input.chars() {
        if v == '\r' {continue;}
        if v == '\n' {cache_word=String::new();} //fix this later on
        cache_word.push(v);
        if find_keyword("# ", &cache_word, &current_action) {

        }
    }
    Ok(result)
}