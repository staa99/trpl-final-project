# TRPL Final Project

This is my take on the final project on The Rust Programming Language book.
I decided to challenge myself to build it before referring to the guide in the book,
and that's why the scope is a little larger than what's covered in the book. It was
a great learning experience.

My most surprising finding when building my solution was the effect of temporary lifetime
extension on mutexes. It's not that surprising in hindsight, but I didn't even know temporary
lifetime extension was a thing. Compare the two snippets and see if you can identify the problem

```
loop {
    let Ok(message) = receiver.lock().unwrap().recv() else {
        break
    };
    
    match message {
        Message::Terminate => break,
        Message::Task(task) => {
            task();
        }
    }
}
```

```
while let Ok(message) = receiver.lock().unwrap().recv() {
    match message {
        Message::Terminate => break,
        Message::Task(task) => {
            task();
        }
    }
    continue;
}
```

Overall, this was a great read and I feel ready to take my first stab at a real life project.
I'll be working on the project I referred to in this
article: https://staanotes.medium.com/an-86x-pdf-optimization-story-1b6a84a8ba0e
