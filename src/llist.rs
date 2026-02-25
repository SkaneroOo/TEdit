use std::{cell::RefCell, fs::File, io::{BufRead, BufReader, Error, Seek as _}, rc::Rc};

#[derive(Debug, Clone, Copy)]
pub struct Pos {
    pub x: u16,
    pub y: u16
}

pub struct LList {
    root: LLink,
    end: LLink,
    pub current: LLink,
    pub cursor: Pos,
    pub size: usize,
    pub file: File
}

type LLink = Option<Rc<RefCell<LLNode>>>;
type RLLink = Rc<RefCell<LLNode>>;

pub struct LLNode {
    pub prev: LLink,
    pub next: LLink,
    pub value: String,
}

impl LLNode {
    fn new(value: &dyn AsRef<String>) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(LLNode { 
            prev: None,
            next: None, 
            value: value.as_ref().to_owned()
        }))
    }

    fn new_empty() -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(LLNode { 
            prev: None,
            next: None, 
            value: "".to_string()
        }))
    }

    fn raw_new<T: AsRef<str>>(value: T) -> Self {
        LLNode {
            prev: None, 
            next: None, 
            value: value.as_ref().to_owned()
        }
    }

    fn wrap(self) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(self))
    }
}

// impl Into<LLNode> for &dyn AsRef<String> {
//     fn into(self) -> LLNode {
//         LLNode::raw_new(self)
//     }
// }

impl <T: AsRef<str>> From<T> for LLNode {
    fn from(value: T) -> Self {
        LLNode::raw_new(value.as_ref())
    }
}

impl LList {
    pub fn new(file: File) -> Self {
        Self {
            root: None,
            end: None,
            current: None,
            cursor: Pos { x: 0, y: 0 },
            size: 0,
            file
        }
    }

    pub fn from_file(file: File) -> Result<Self, Error> {
        let mut llist = LList::new(file);
        let reader = BufReader::new(llist.file.try_clone().unwrap());
        for line in reader.lines() {
            llist.push(line?);
        }
        llist.file.rewind()?;
        Ok(llist)
    }

    fn push<T: Into<LLNode>>(&mut self, line: T) -> &Self {
        let node = line.into().wrap();
        if let Some(end) = &self.end {
            node.borrow_mut().prev = Some(end.clone());
            end.borrow_mut().next = Some(node.clone())
        }
        if self.root.is_none() {
            self.root = Some(node.clone());
        }
        if self.current.is_none() {
            self.current = Some(node.clone());
        }
        self.end = Some(node.clone());
        self.size += 1;
        self
    }

    fn insert_next(&mut self, node: RLLink) {
        if self.current.is_none() {
            return
        }
        let current = self.current.as_ref().unwrap();
        let next = current.borrow_mut().next.clone();
        {
            let mut bnode = node.borrow_mut();
            bnode.next = next;
            bnode.prev = Some(current.clone());
        }
        self.size += 1;
    }

    fn insert_prev(&mut self, node: RLLink) {
        if self.current.is_none() {
            return
        }
        let current = self.current.as_ref().unwrap();
        let prev = current.borrow_mut().prev.clone();
        {
            let mut bnode = node.borrow_mut();
            bnode.next = Some(current.clone());
            bnode.prev = prev;
        }
        self.current = Some(node);
        self.size += 1;
    }

    pub fn move_down(&mut self, n: usize) {
        if self.current.is_none() {
            return
        }
        let mut moved = 0;
        let mut node = self.current.clone();
        for _ in 0..n {
            let next = node.as_ref().unwrap().borrow().next.clone();
            if next.is_none() {
                break;
            }
            node = next;
            moved += 1;
        }
        self.cursor.y += moved;
        self.current = node;
    }

    pub fn move_up(&mut self, n: usize) {
        if self.current.is_none() {
            return
        }
        let mut moved = 0;
        let mut node = self.current.clone();
        for _ in 0..n {
            let prev = node.as_ref().unwrap().borrow().prev.clone();
            if prev.is_none() {
                break;
            }
            node = prev;
            moved += 1;
        }
        self.cursor.y -= moved;
        self.current = node;
    }

    pub fn dbg(&self) {
        let mut node = self.root.clone();
        let mut i = 0;
        let nums = self.size.to_string().len();
        while node.as_ref().is_some() {
            print!("{:>nums$} {}", i+1, if i == self.cursor.y {">>> "} else {"    "});
            let cloned = node.clone().unwrap();
            print!("{}\r\n", cloned.borrow().value);
            node = cloned.borrow().next.clone();
            i += 1;
        }
    }
}