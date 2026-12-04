// 06 - Interior mutability: Cell, RefCell, Rc<RefCell>, Arc<Mutex>
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    // Cell: tipe Copy, borrow dicek saat compile time
    let hits = Cell::new(0);
    hits.set(hits.get() + 1);
    hits.set(hits.get() + 1);
    println!("cell = {}", hits.get());

    // RefCell: borrow dicek saat runtime
    let log = RefCell::new(Vec::new());
    log.borrow_mut().push("dimulai".to_string());
    log.borrow_mut().push("berjalan".to_string());
    println!("refcell = {:?}", log.borrow());

    // Rc<RefCell<T>>: banyak pemilik single-thread + mutable bersama
    let shared = Rc::new(RefCell::new(0));
    let left = Rc::clone(&shared);
    let right = Rc::clone(&shared);
    *left.borrow_mut() += 5;
    *right.borrow_mut() += 5;
    println!("rc refcell = {}", shared.borrow());

    // Arc<Mutex<T>>: shared aman multi-thread
    let counter = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();
    for _ in 0..4 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            let mut value = counter.lock().unwrap();
            *value += 1;
        }));
    }
    for handle in handles {
        handle.join().unwrap();
    }
    println!("arc mutex = {}", *counter.lock().unwrap());
}
