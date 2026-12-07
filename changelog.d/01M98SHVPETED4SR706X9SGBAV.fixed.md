The type-alias veto no longer lets an alias named like an imported type in an unrelated crate hide that type, so its method calls resolve to the real callee instead of fanning out by name.
