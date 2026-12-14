Stepper {
    active: active_step(),
    orientation: StepperOrientation::Horizontal,
    allow_click_completed: true,
    on_change: move |step| active_step.set(step),

    StepperStep {
        step: 0,
        label: "Identity".to_string(),
        description: Some("HSM Keys & ID".to_string()),
        icon: Some(SvgIcon::from(IconKind::Key)),
        div { class: "p-4 rounded-xl bg-white/[0.02] border border-white/[0.08]",
            "Step 1 content..."
        }
    }
    StepperStep {
        step: 1,
        label: "Mesh Network".to_string(),
        description: Some("P2P Topology".to_string()),
        icon: Some(SvgIcon::from(IconKind::Radio)),
        div { class: "p-4 rounded-xl bg-white/[0.02] border border-white/[0.08]",
            "Step 2 content..."
        }
    }
    StepperStep {
        step: 2,
        label: "Security".to_string(),
        description: Some("Post-Quantum ML-KEM".to_string()),
        icon: Some(SvgIcon::from(IconKind::ShieldCheck)),
        div { class: "p-4 rounded-xl bg-white/[0.02] border border-white/[0.08]",
            "Step 3 content..."
        }
    }
    StepperCompleted {
        div { class: "p-6 rounded-xl bg-white/[0.03] border sd-border-accent text-center",
            "Node provisioning completed successfully!"
        }
    }
}
