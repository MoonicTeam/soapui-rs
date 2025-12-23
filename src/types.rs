use bsoap::LuaValue;

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Action {
    HelloWorld,
    GetVersion,
    OpenJob,
    OpenJobEx,
    BatchJob,
    BatchJobEx,
    CloseJob,
    RenewLease,
    ExecuteScript,
}

impl Action {
    pub fn all() -> [Action; 9] {
        [
            Action::HelloWorld,
            Action::GetVersion,
            Action::OpenJob,
            Action::OpenJobEx,
            Action::BatchJob,
            Action::BatchJobEx,
            Action::CloseJob,
            Action::RenewLease,
            Action::ExecuteScript,
        ]
    }
}

pub struct LogEntry {
    pub timestamp: String,
    pub action: Action,
    pub status: String,
    pub raw_response: String,
    pub parsed_result: Option<String>,
    pub show_raw: bool,
    pub duration: String,
}

#[derive(Clone, PartialEq, Debug)]
pub enum ArgType {
    String,
    Number,
    Boolean,
}

pub struct LuaArgEntry {
    pub arg_type: ArgType,
    pub value: String,
}
