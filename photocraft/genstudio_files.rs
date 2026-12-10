//! GenGate file requests through PhotoCraft's asynchronous host service.
use crate::PhotocraftApp;
use craft::host::{FileFilter, PickKind, PickRequest, Picked};
use serde_json::Value;

#[derive(Clone,Debug)]
pub enum Request {
    Open { multiple: bool, initial_dir: Option<String>, extensions: Option<Vec<String>> },
    Folder { initial_dir: Option<String> },
}
#[derive(Clone,Debug)]
pub enum Answer {
    Paths(Vec<String>),
    FolderTo(String),
    Contents(String, Vec<u8>),
}

#[cfg(test)]
pub struct Asked(std::sync::Arc<std::sync::Mutex<Vec<Request>>>);
#[cfg(test)]
impl Asked {
    pub fn borrow(&self)->std::sync::MutexGuard<'_,Vec<Request>> {
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
#[cfg(test)]
pub fn fake(answers:Vec<Option<Answer>>)->(std::sync::Arc<dyn craft::host::Files>,Asked) {
    use std::{collections::{VecDeque,HashMap},sync::{Arc,Mutex}};
    struct State {next:u64,choices:VecDeque<Option<Answer>>,answers:HashMap<u64,Picked>}
    struct Fake {state:Mutex<State>,asked:Arc<Mutex<Vec<Request>>>}
    impl craft::host::Files for Fake {
        fn read(&self,_path:&std::path::Path)->Result<Vec<u8>,craft::host::FileError> {Err(craft::host::FileError::Unsupported)}
        fn write(&self,_path:&std::path::Path,_bytes:&[u8],_intent:craft::host::WriteIntent)->Result<bool,craft::host::FileError> {Err(craft::host::FileError::Unsupported)}
        fn last_folder(&self,_purpose:&str)->Option<std::path::PathBuf> {None}
        fn save(&self,request:PickRequest,_bytes:Vec<u8>)->craft::host::PickId {self.pick(request)}
        fn can_pick(&self)->bool {true}
        fn browser_saves(&self)->bool {false}
        fn pick(&self,pick:PickRequest)->craft::host::PickId {
            let request=if pick.kind==PickKind::Folder {Request::Folder {initial_dir:pick.directory.map(|p|p.to_string_lossy().into_owned())}}
                else {Request::Open {multiple:pick.kind==PickKind::OpenMany,initial_dir:pick.directory.map(|p|p.to_string_lossy().into_owned()),extensions:pick.filters.first().map(|f|f.extensions.clone())}};
            self.asked.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(request);
            let mut state=self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            state.next+=1;let id=state.next;
            let answer=match state.choices.pop_front().flatten() {
                Some(Answer::FolderTo(path))=>Picked::Paths(vec![path.into()]),
                Some(Answer::Paths(paths))=>Picked::Paths(paths.into_iter().map(Into::into).collect()),
                Some(Answer::Contents(name,bytes))=>Picked::Contents(vec![(name,bytes)]),
                None=>Picked::Cancelled,
            };
            state.answers.insert(id,answer);craft::host::PickId(id)
        }
        fn take_answer(&self,id:craft::host::PickId)->Option<Picked> {self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner).answers.remove(&id.0)}
        fn forget(&self,id:craft::host::PickId) {self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner).answers.remove(&id.0);}
        fn pending_pick(&self)->Option<craft::host::PendingPick> {None}
    }
    let asked=Arc::new(Mutex::new(Vec::new()));
    (Arc::new(Fake {state:Mutex::new(State {next:0,choices:answers.into(),answers:HashMap::new()}),asked:Arc::clone(&asked)}),Asked(asked))
}
pub fn os_files(files:Vec<egui::DroppedFileHandle>)->Vec<craft::ui::runtime::drag::OsFile> {
    files.into_iter().map(|file| {
        let mut result=craft::ui::runtime::drag::OsFile::default();
        result.path=Some(file.path().to_path_buf());
        result.name=file.path().file_name().map_or_else(||"Reference".into(),|name|name.to_string_lossy().into_owned());
        result
    }).collect()
}
impl PhotocraftApp {
    pub(crate) fn ask_gengate_file(&mut self, request: Request,
        then: impl FnOnce(&mut Self, Answer) -> Result<Value, String> + 'static) -> Result<Value, String> {
        let folder = matches!(request, Request::Folder {..});
        let (mut pick, directory, extensions) = match request {
            Request::Folder { initial_dir } => (PickRequest::folder("gengate-models"), initial_dir, None),
            Request::Open { multiple, initial_dir, extensions } =>
                (PickRequest::new(if multiple {PickKind::OpenMany} else {PickKind::Open}, "gengate-files"),initial_dir,extensions),
        };
        if let Some(directory) = directory { pick.directory = Some(directory.into()); }
        if let Some(extensions) = extensions {
            let extensions: Vec<&str> = extensions.iter().map(String::as_str).collect();
            pick.filters.push(FileFilter::new("GenGate files", &extensions));
        }
        self.ask_file(pick, move |app, picked| {
            let answer = match picked {
                Picked::Paths(paths) if folder => Answer::FolderTo(paths.first().ok_or("No folder selected")?.to_string_lossy().into_owned()),
                Picked::Paths(paths) => Answer::Paths(paths.iter().map(|p| p.to_string_lossy().into_owned()).collect()),
                Picked::Contents(mut files) if files.len() == 1 => { let (name,bytes)=files.remove(0); Answer::Contents(name,bytes) },
                _ => return Err("Choose one file on this computer".into()),
            };
            then(app,answer)
        })
    }
}
