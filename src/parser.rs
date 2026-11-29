use std::collections::HashMap;
use std::env::consts::OS;
use std::fs;
use std::fs::{File};
use std::io::{BufReader, Write};
use std::path::Path;
use chrono::{ NaiveDateTime, ParseError};
use clap::error::ErrorKind;
use xml::EventReader;
use xml::reader::XmlEvent;
use crate::error::PlcsvError;
use crate::parser::ExtAttrsField::FieldId;
use crate::parser::Fields::{Name, ID, StartDate, FinishDate, TaskExtAttr};

const BOM : [u8; 3] = [0xEFu8, 0xBBu8, 0xBFu8];

pub async fn parse_csv(input_path: &Path, output_path: &Path, overwrite: &bool) -> Result<(), PlcsvError> {
    let (tasks, extra_attrs_names) = load_xml(input_path)?;

    let mut output_file : File;
    if *overwrite {
        output_file = File::create(output_path)?;
    } else {
        fs::create_dir_all(output_path.parent().unwrap())?;
        let res = File::create_new(output_path);
        if let Err(e) = &res {
            if e.kind() == std::io::ErrorKind::AlreadyExists {
                return Err(PlcsvError::new(ErrorKind::Io, "The output file already exists, use --force if you want to overwrite it."));
            }
        }
        output_file = res?;
    }

    if OS == "windows" {
        // Include the BOM at the beginning or else Navisworks won't take it.
        output_file.write_all(&BOM)?;
    }

    let mut wtr = csv::WriterBuilder::new()
        .delimiter(b',')
        .from_writer(&mut output_file);

    println!("Parsing {input_path:?} into {output_path:?}...");

    let mut headers = vec![String::from("ID"), String::from("Name"), String::from("StartDate"), String::from("EndDate")];
    headers.extend(extra_attrs_names.to_vec().into_iter());
    wtr.write_record(headers)?;


    for task in tasks {
        if task.extended_attr.is_none() {
            return Err(PlcsvError::new(ErrorKind::Io, "Internal error"))
        }

        if let Some(ext_attrs) = &task.extended_attr {
            let mut base_values = vec![task.id, task.name, task.start_date.format("%Y-%m-%d %H:%M:%S").to_string(), task.finish_date.format("%Y-%m-%d %H:%M:%S").to_string()];
            let values_extension : Vec<_> = extra_attrs_names.iter().map(|name| {
                String::from(ext_attrs.get(name).unwrap())
            }).collect();

            base_values.extend(values_extension.into_iter());

            wtr.write_record(base_values)?;
        }
    }
    println!("Successfully parsed file!");
    Ok(())
}


fn load_xml(input_path: &Path) -> Result<(Vec<Task>, Vec<String>), PlcsvError> {
    let file = File::open(input_path)?;
    let file = BufReader::new(file);

    let parser = EventReader::new(file);

    let file_kind = infer::get_from_path(input_path)?;

    if file_kind.is_none() {
        return Err(PlcsvError::new(ErrorKind::Io, "The input file must be an XML file!"));
    }

    if let Some(filetype) = file_kind {
        if filetype.extension() != "xml" {
            return Err(PlcsvError::new(ErrorKind::Io, "The input file must be an XML file!"));
        }
    }

    println!("Loading {input_path:?}...");

    let mut depth = 0;

    let mut in_task = false;
    let mut in_extended_def = false;
    let mut is_right_schema = false;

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
            Ok(XmlEvent::StartElement { name, namespace, .. }) => {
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
                    "Project" => {
                        match namespace.get("") {
                            None => {
                                return Err(PlcsvError::new(ErrorKind::Io, "The input XML file must follow the Microsoft Project (https://schemas.microsoft.com/project) schema!")); // Wrong schema. Return early. Unlikely to trigger at this point anyway
                            },
                            Some(schema) => {
                                if (schema != "http://schemas.microsoft.com/project") && (schema != "https://schemas.microsoft.com/project") {
                                  return Err(PlcsvError::new(ErrorKind::Io, "The input XML file must follow the Microsoft Project (https://schemas.microsoft.com/project) schema!"));
                                }
                                is_right_schema = true;
                            }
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

    if !is_right_schema { // Final check after having read the whole file
        return Err(PlcsvError::new(ErrorKind::Io, "The input XML file must follow the Microsoft Project (https://schemas.microsoft.com/project) schema!"));
    }

    let extra_attrs_names:Vec<_>= file_extended_attr_map.iter().map(|entry| String::from(entry.1)).collect();

    let tasks : Vec<Task>= tasks.into_iter().map(|mut task| {
        let mut existing = vec![];
        let mut new_attrs : Vec<_> = task.raw_extended_attr.unwrap().into_iter().map(|attr| {
            let name = file_extended_attr_map.get(&attr.0).unwrap();
            existing.push(String::from(name));
            (String::from(name), attr.1)
        }).collect();

        let missing_attrs: Vec<_> = extra_attrs_names.iter().filter(|value| {!existing.contains(value)}).map(|name| {(String::from(name), String::from(""))}).collect();
        new_attrs.extend(missing_attrs.into_iter());

        let mut attrs_map:HashMap<String, String> = HashMap::new();
        new_attrs.into_iter().for_each(|(name, value)| {attrs_map.insert(name, value);});

        task.raw_extended_attr = None;
        task.extended_attr = Some(attrs_map);

        task
    }).collect();
    Ok((tasks, extra_attrs_names))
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
    raw_extended_attr: Option<Vec<(String, String)>>,
    extended_attr: Option<HashMap<String, String>>,
}

impl Task {
    fn new (id: &str, name: &str, start_date: &str, finish_date: &str, extended_attrs : &Vec<(String, String)>) -> Result<Self, ParseError> {
        Ok(Task {id: String::from(id), name: String::from(name), start_date: NaiveDateTime::parse_from_str(start_date, "%Y-%m-%dT%H:%M:%S")?, finish_date: NaiveDateTime::parse_from_str(finish_date, "%Y-%m-%dT%H:%M:%S")?, raw_extended_attr: Some(extended_attrs.to_vec()), extended_attr: None})
    }
}