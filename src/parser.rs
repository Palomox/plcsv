use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use chrono::{ NaiveDateTime, ParseError};
use xml::EventReader;
use xml::reader::XmlEvent;
use crate::error::PlcsvError;
use crate::parser::ExtAttrsField::FieldId;
use crate::parser::Fields::{Name, ID, StartDate, FinishDate, TaskExtAttr};

pub async fn parse_csv(input_path: &Path, output_path: &Path) -> Result<(), PlcsvError> {
    let tasks = load_xml(input_path)?;
    println!("Parsing {input_path:?} into {output_path:?}...");


    Ok(())
}


pub fn load_xml(input_path: &Path) -> Result<Vec<Task>, PlcsvError> {
    let file = File::open(input_path)?;
    let file = BufReader::new(file);

    let parser = EventReader::new(file);
    println!("Loading {input_path:?}...");
    let mut depth = 0;

    let mut in_task = false;
    let mut in_extended_def = false;

    let mut field : Option<Fields> = None;
    let mut ext_attr_field : Option<ExtAttrsField> = None;
    let mut file_extended_attr_map : HashMap<String, String> = HashMap::new();


    let mut current_id = String::new();
    let mut current_start_d = String::new();
    let mut current_end_d = String::new();
    let mut current_name = String::new();
    let mut current_extended_attr: Vec<(String, String)> = vec![];


    let mut tasks: Vec<Task> = vec![];

    for e in parser {
        match e {
            Ok(XmlEvent::Characters(string)) => {
                if let Some(actual_field) = &field {
                    match actual_field {
                        ID => {
                            current_id = string;
                        }
                        StartDate => {
                            current_start_d = string;
                        }
                        FinishDate => {
                            current_end_d = string;
                        }
                        Name => {
                            current_name = string;
                        }
                        TaskExtAttr(None) => {
                            field = Some(TaskExtAttr(Some(string)));
                        },
                        TaskExtAttr(Some(attr_id)) => {
                            current_extended_attr.push((String::from(attr_id), string));
                        }
                    }
                } else if in_extended_def {
                    if let Some(actual_field) = &ext_attr_field {
                        match actual_field {
                            FieldId(None) => {
                                ext_attr_field = Some(FieldId(Some(string)))
                            }
                            FieldId(Some(id)) => {
                                file_extended_attr_map.insert(String::from(id), string);
                            }
                        }
                    }
                }
            }
            Ok(XmlEvent::StartElement { name, .. }) => {
                match name.local_name.as_str() {
                    "Task" => {
                        in_task = true;
                    },
                    "ID" => {
                        if in_task {
                            field = Some(ID);
                        }
                    },
                    "Name" => {
                        if in_task {
                            field = Some(Name);
                        }
                    },
                    "Start" => {
                        if in_task {
                            field = Some(StartDate);
                        }
                    },
                    "Finish" => {
                        if in_task {
                            field = Some(FinishDate);
                        }
                    },
                    "ExtendedAttribute" => {
                        if depth == 2 {
                            in_extended_def = true;
                        }
                    },
                    "FieldID" => {
                        if in_task {
                            field = Some(TaskExtAttr(None));
                        } else if in_extended_def {
                            ext_attr_field = Some(FieldId(None));
                        }
                    },

                    _ => {
                    }
                }
                depth +=1;
            },
            Ok(XmlEvent::EndElement { name, ..}) => {
                match name.local_name.as_str() {
                    "Task" => {
                        in_task = false;
                        let task = Task::new(&current_id, &current_name, &current_start_d, &current_end_d, &current_extended_attr)?;
                        tasks.push(task);
                        current_extended_attr.clear();
                    }
                    "ID" | "Name" | "Start" | "Finish" => {
                        if in_task {
                            field = None;
                        }
                    }
                    "ExtendedAttribute" => {
                        if in_task {
                            field = None
                        } else if depth == 3 {
                            in_extended_def = false;
                        }
                    },
                    "Value" => {
                        if in_task {
                            field = None;
                        }
                    },
                    "FieldName" => {
                        if in_extended_def {
                            ext_attr_field = None;
                        }
                    }
                    _ => {}
                }
                depth -=1;
            }
            _ => {}
        }
    }

    let tasks : Vec<Task>= tasks.into_iter().map(|mut task| {
        let new_attrs : Vec<_> = task.extended_attr.into_iter().map(|attr| {(String::from(file_extended_attr_map.get(&attr.0).unwrap()), attr.1) }).collect();
        task.extended_attr = new_attrs;
        task
    }).collect();
    Ok(tasks)
}

enum Fields {
    ID,
    Name,
    StartDate,
    FinishDate,
    TaskExtAttr(Option<String>),
}

enum ExtAttrsField {
    FieldId(Option<String>),
}

#[derive(Debug)]
struct Task {
    id: String,
    name: String,
    start_date: NaiveDateTime,
    finish_date: NaiveDateTime,
    extended_attr: Vec<(String, String)>,
}

impl Task {
    fn new (id: &str, name: &str, start_date: &str, finish_date: &str, extended_attrs : &Vec<(String, String)>) -> Result<Self, ParseError> {
        Ok(Task {id: String::from(id), name: String::from(name), start_date: NaiveDateTime::parse_from_str(start_date, "%Y-%m-%dT%H:%M:%S")?, finish_date: NaiveDateTime::parse_from_str(finish_date, "%Y-%m-%dT%H:%M:%S")?, extended_attr: extended_attrs.to_vec()})
    }
}