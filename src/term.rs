use crate::imports::*;

pub struct Process {
    pub pid: u32,
    pub state: bool,
    pub args: Option<Vec<String>>,
}

pub struct Term {
    pub ps: HashMap<u64, Process>,
    pub planes: HashMap<u64, MemoryRenderBuffer>,
    pub fonts: FontSystem,
    pub cache: SwashCache,
    pub buffer: TextBuffer,
}

impl Term {
    // pub fn new(&mut self, w: i32, h: i32) -> Self {
    //     Self {
    //         ps: HashMap::new(),
    //         planes: HashMap::new(),
    //     }
    // }
}
