/*
    this file is a hell of a nightmare to work with
    i re-written this file for like 7 times already omg

*/
struct Asterisk {
    first_count: u8,
    end_count: u8,
    first_ast_pos: usize,
    content: String,
    exist: bool
}
impl Asterisk {
    fn convert_inner_html(&self) -> String {
        match self.first_count {
            1 => {
                format!("<em>{}</em>", self.content)
            },
            2 => {
                format!("<strong>{}</strong>", self.content)
            },
            3 => {
                format!("<strong><em>{}</em></strong>", self.content)
            },
            _ => {
                format!("<strong><em>{}</em></strong>", self.content)
            }
        }
    }
}
struct Backtick {
    count: u8,
    last: usize,
    content: String,
    exist: bool
}
struct link {
    content: String,
    link: String,
    p_first: usize,
    b_first: usize
}
#[derive(Clone)]
enum HtmlAction {
    Header(u8), // u8 is the header size like h1, h2, etc
    Paragraph,
    UnorderedLists(u8), // u8 is the layer of how deep they are
    OrderedLists
}

/* impl HtmlAction {
    pub fn unwrap(self) -> (Option<TextShapeAction>, Option<u8>) {
        match self {
            HtmlAction::Header(a, b) => (Some(a), Some(b)),
            HtmlAction::Paragraph(a) => (Some(a), None),
            HtmlAction::UnorderedLists(a, b) => (Some(a), Some(b)),
            HtmlAction::OrderedLists(a) => (Some(a), None)
        }
    }
} */
/* fn find_keyword(start: &str, end: &str, cache_words: &str, current_action: &HtmlAction) -> Option<String> {
    if cache_words.contains(start) && cache_words.contains(end) {
        if end == "" {
            if cache_words.split_once(start).unwrap().0 == "" {
                return Some(String::from(cache_words.split_once(start).unwrap().0));
            }
            return None;
        } else {
            if cache_words.split_once(start).unwrap().0 == "" && cache_words.rsplit_once(end).unwrap().0 == "" {
                return Some(String::from(cache_words.split_once(start).unwrap().1.rsplit_once(end).unwrap().1));
            }
            return None;
        }
    }
    None
} */

/* fn add_header(current_actoin: &HtmlAction, result: &mut String, is_ending: bool) {
    if is_ending {
        result.push_str(format!("</div{}>", current_actoin.clone().unwrap().1.unwrap()).as_str());
    } else {
        // i forgot what i was doing wait
    }
} */

fn asterisk_handler(cache_word: &String, last_seen_ast: Option<usize>, ) {

}

pub fn convert_inner_html(input: String) -> Result<String, String> {
    let mut result = String::new();
    let mut cache_word = String::new();
    let mut current_action: HtmlAction = HtmlAction::Paragraph; //default
    let mut ast_track = Asterisk {first_count: 0, end_count: 0, first_ast_pos: usize::MAX, content: String::new(), exist: false};
    // let mut ignore_char = false;

    for (i, v) in input.chars().enumerate() {
        if v == '\r' {continue;}
        if v == '\n' {
            cache_word=String::new();
        } else {

            match current_action {
                HtmlAction::Paragraph => {
                    cache_word.push(v);
                    match cache_word.as_str() {
                        "# " => {current_action = HtmlAction::Header(1)},
                        "## " => {current_action = HtmlAction::Header(2)},
                        "### " => {current_action = HtmlAction::Header(3)},
                        "- " => {current_action = HtmlAction::UnorderedLists(1)},
                        "    - " => {current_action = HtmlAction::UnorderedLists(2)},
                        "        - " => {current_action = HtmlAction::UnorderedLists(3)},
                        "* " => {current_action = HtmlAction::UnorderedLists(1)},
                        "    * " => {current_action = HtmlAction::UnorderedLists(2)},
                        "        * " => {current_action = HtmlAction::UnorderedLists(3)},
            
                        _ => {
                            if cache_word.contains('.') {
                                if cache_word.split_once('.').unwrap().0.chars().all(|x| x.is_ascii_digit()) {
                                    
                                }
                            }
                        }
                    }
                },
                _ => {
                    if cache_word.chars().last().unwrap() != '\\' {
                        if v == '*' {
                            if ast_track.exist {
                                ast_track.end_count += 1; //continue this
                                if ast_track.first_count == ast_track.end_count {
                                    cache_word = cache_word.chars().take(ast_track.first_ast_pos).collect();
                                    cache_word.push_str(&ast_track.convert_inner_html());
                                }
                            } else {
                                if ast_track.first_count == 0 {ast_track.first_ast_pos = i}
                                ast_track.first_count += 1;
                            }
                        }
                    }
                    cache_word.push(v);
                }
            }
        }
    }
    Ok(result.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;").replace("\"", "&quot;").replace("'", "&apos;"))
}
