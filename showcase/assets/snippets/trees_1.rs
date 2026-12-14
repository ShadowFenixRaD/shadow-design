TreeView {
    nodes: vec![
        TreeNode::new("node-0", "Nodo Creatore #00")
            .with_icon(IconKind::Radio.into())
            .with_sublabel("Root Mesh • 0ms")
            .with_badge("CREATOR")
            .with_children(vec![
                TreeNode::new("node-1", "Router Mesh #01")
                    .with_icon(IconKind::Server.into())
                    .with_sublabel("8ms • 1 hop")
                    .with_badge("ONLINE")
                    .with_children(vec![
                        TreeNode::new("node-1-1", "Subordinato 1.1").with_sublabel("18ms • 2 hops"),
                        TreeNode::new("node-1-2", "Subordinato 1.2").with_sublabel("24ms • 2 hops"),
                    ]),
            ]),
    ],
    selected_id: Some(selected_node),
}
