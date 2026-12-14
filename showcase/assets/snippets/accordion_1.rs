// Accordion supporting multiple expansion and separated styles
Accordion {
    multiple: true,
    variant: AccordionVariant::Separated,
    default_value: vec!["mesh-routing".into()],

    AccordionItem { value: "mesh-routing".into(),
        AccordionControl { icon: Some(IconKind::Radio), "Mesh & P2P Routing" }
        AccordionPanel {
            p { "Encrypted peer-to-peer topology management with Noise key exchange." }
        }
    }

    AccordionItem { value: "security".into(),
        AccordionControl { icon: Some(IconKind::Eye), "Cryptographic Security" }
        AccordionPanel {
            p { "Tamper-proof Ed25519 and ChaCha20-Poly1305 algorithms." }
        }
    }

    AccordionItem { value: "backup".into(), disabled: true,
        AccordionControl { icon: Some(IconKind::Terminal), "Cluster Snapshot (Disabled)" }
        AccordionPanel {
            p { "Module not active on the current node." }
        }
    }
}

// Standalone Collapsible primitive
Collapsible { open: is_open,
    p { "Fluid independent collapsible content..." }
}
