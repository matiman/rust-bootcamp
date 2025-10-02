use std::{collections::HashMap, vec};

pub enum Status {
    // TODO: add fields (make sure the fields are public)
    OPEN,
    INPROGRESS,
    CLOSED,
}

pub struct Info {
    pub name: String,
    pub description: String,
}

pub struct Epic {
    // TODO: add fields (make sure the fields are public)
    pub details: Info,
    pub status: Status,
    pub stories: Vec<Story>,
}

impl Epic {
    pub fn new(name: String, description: String) -> Self {
        Epic {
            details: { Info { name, description } },
            status: Status::OPEN,
            stories: vec![],
        }
        // by default the status should be set to open and the stories should be an empty vector
    }
}

pub struct Story {
    // TODO: add fields (make sure the fields are public)
    pub details: Info,
    pub status: Status,
}

impl Story {
    pub fn new(name: String, description: String) -> Self {
        Story {
            details: Info { name, description },
            status: Status::OPEN,
        } // by default the status should be set to open
    }
}

pub struct DBState {
    // This struct represents the entire db state which includes the last_item_id, epics, and stories
    // TODO: add fields (make sure the fields are public)
    pub last_item_id: u32,
    pub epics: HashMap<u32, Epic>,
    pub stories: HashMap<u32, Story>,
}
