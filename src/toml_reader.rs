#[derive(Clone)]
pub struct  Variable {
    pub key: String,
    pub value: String,
}

#[derive(Clone)]
pub struct  Section {
    pub name: String,
    pub variables: Vec<Variable>
}

impl Section {
    pub fn find_variable(&self, target: &str) -> Option<&Variable> {
        self.variables.iter().find(|x| x.key == target)
    }
}

#[derive(Clone)]
pub struct TOML {
    pub global: Vec<Variable>,
    pub sections: Vec<Section>
}

impl TOML {
    pub fn find_section(&self, target: &str) -> Option<&Section> {
        self.sections.iter().find(|x| x.name == target)
    }

    pub fn find_variable_global(&self, target: &str) -> Option<&Variable> {
        self.global.iter().find(|x| x.key == target)
    }
}

fn get_char_untill(input: String, untill: char) -> String {
    match input.split_once(untill) {
        Some((a, _)) => {String::from(a)},
        None => {input}
    }
}
fn has_symbol(input: &str) -> bool {
    !input.chars().all(|x| x.is_alphanumeric() || x == '_' || x == '-')
}

pub fn read(input: String) -> Result<TOML, String> {
    //good lord someone reminded me that struct exist
    //cuz the return type used to be this lol
    //Result<(Option<Vec<(String, Vec<(String, String)>)>>, Option<Vec<(String, String)>>), String>
    //i love reinvent stuff lmao
    let mut result:TOML = TOML { global: Vec::new(), sections: Vec::new()};
    let filtered_input:String = input.chars().filter(|x| *x != '\r').collect();

    /*
    
        ATTENTION!!!!!
        all of the code below are SHIT!
        please don't kill me for this and thank you

     */

    let mut current_section:Option<String> = None;
    for (line_count, v) in filtered_input.split('\n').enumerate() {
        let v_clone = String::from(v.trim());
        let mut line_array:Vec<char> = v_clone.chars().collect();
        if line_array.len() == 0 {continue;}
        if line_array[0] == ';' || line_array[0] == '#' {continue;}
        if line_array[0] == '[' {
            if !v_clone.contains(']') {
                return Err(format!("Expected ']' at line {}", line_count+1))
            }
            line_array.remove(0);
            current_section = Some(get_char_untill(line_array.iter().collect::<String>(), ']'));
            if has_symbol(current_section.as_ref().unwrap()) || current_section.as_ref().unwrap().len() == 0 {
                return Err(format!("Invalid naming at line {}", line_count+1))
            }
            if result.sections.iter().any(|x| x.name.as_str() == current_section.as_ref().unwrap()) {
                return Err(format!("Can not have duplicate section at line {}", line_count+1));
            }
            result.sections.push(Section { name: current_section.as_ref().unwrap().clone(), variables: Vec::new() });
            continue;
        }
        if !v.contains('=') {return Err(format!("Expected '=' at line {}", line_count+1))} //confirmed not header or comment because of if statment above
        let split = v_clone.split_once('=').unwrap();
        let var_name = String::from(split.0.trim());
        if has_symbol(&var_name) || var_name.len() == 0 {
            return Err(format!("Invalid naming at line {}", line_count+1))
        }
        let mut var_value = String::from(split.1.trim());
        let mut var_value_vec:Vec<char> = split.1.trim().chars().collect();
        if var_value_vec.len() == 0 {
            return Err(format!("Invalid value at line {}", line_count+1))
        }
        if var_value_vec[0] == '"' {
            let quotations = var_value.split('"').collect::<Vec<&str>>();
            if quotations.len() < 3{
                return Err(format!("Invalid value at line {}", line_count+1))
            } else {
                var_value_vec.remove(0);
                var_value = var_value_vec.iter().collect();
                var_value = var_value.replace("\\\\", "\\").replace("\\n", "\n").replace("\\\"", "\"");
                match var_value.rsplit_once('\"') {
                    Some(vv) => {var_value = String::from(vv.0)},
                    None =>{return Err(format!("Invalid value at line {}", line_count+1))}
                }
            }
        } else {
            var_value = String::from(get_char_untill(get_char_untill(var_value, ';'), '#').trim());
            if var_value.len() == 0 {
                return Err(format!("Invalid value at line {}", line_count+1));
            }
        }

        if current_section.is_none() {
            if result.global.iter().any(|vv| vv.key == var_name) {
                return Err(format!("Can not have duplicate variable at line {}", line_count+1));
            }
            result.global.push( Variable { key: var_name, value: var_value });
        } else {
            for vv in &mut result.sections {
                if vv.name.as_str() == current_section.as_ref().unwrap() {
                    if vv.variables.iter().any(|vvv| vvv.key == var_name) {
                        return Err(format!("Can not have duplicate variable at line {}", line_count+1));
                    }
                    vv.variables.push( Variable { key: var_name, value: var_value });
                    break;
                }
            }
        }
    }
    Ok(result)
}