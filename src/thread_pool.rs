use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::thread::JoinHandle;

const POOL_SIZE: usize = 10;

type Task = Box<dyn Send + 'static + FnOnce() -> ()>;

enum Message {
    Terminate,
    Task(Task),
}

pub struct ThreadPool {
    thread_handles: Vec<JoinHandle<()>>,
    sender: Sender<Message>,
}

impl ThreadPool {
    pub fn new() -> ThreadPool {
        let (sender, receiver) = channel::<Message>();
        let receiver = Arc::new(Mutex::new(receiver));
        let mut thread_handles = Vec::with_capacity(POOL_SIZE);

        for _ in 0..POOL_SIZE {
            thread_handles.push(Self::spawn_thread(Arc::clone(&receiver)));
        }

        ThreadPool {
            thread_handles,
            sender,
        }
    }

    pub fn spawn<F>(self: &Self, task: F)
    where
        F: FnOnce() -> (),
        F: Send + 'static,
    {
        self.sender.send(Message::Task(Box::new(task))).unwrap();
    }

    fn spawn_thread(receiver: Arc<Mutex<Receiver<Message>>>) -> JoinHandle<()> {
        thread::spawn(move || {
            loop {
                let Ok(message) = receiver.lock().unwrap().recv() else {
                    break;
                };

                match message {
                    Message::Terminate => break,
                    Message::Task(task) => {
                        task();
                    }
                }
            }
        })
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        for _ in &self.thread_handles {
            self.sender.send(Message::Terminate).unwrap_or(());
        }

        while let Some(handle) = self.thread_handles.pop() {
            handle.join().unwrap();
        }
    }
}
