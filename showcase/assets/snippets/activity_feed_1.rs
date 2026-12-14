ActivityFeed {
    items: events,
    allow_replies: true,
    on_reply: move |(id, text)| {
        println!("New comment on event {id}: {text}");
    },
}
