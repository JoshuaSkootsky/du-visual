# Code Organization Principles

## The Core Philosophy

Within a crate (program): Use flat modules and descriptive prefixed names (`world_add`) rather than deep hierarchies (`world::add`).

Across crate boundaries (libraries): Rely on the crate name as the namespace (import-site namespacing), exactly as Rust already does.

## Practical Guidelines for Rust

### 1. Keep modules flat and use prefixes

Don't nest modules just to create namespaces. Instead of:

```rust
// world/entities.rs
pub fn add(w: &mut World, e: Entity) { }

// Usage
world::entities::add(&mut w, e);  // Hard to grep, needs IDE
```

Do this:

```rust
// world.rs or flat structure
pub fn world_add(w: &mut World, e: Entity) { }

// Usage
world_add(&mut w, e);  // Grep-friendly, works in any editor
```

### 2. Use pub use to flatten your API

If you must organize files into directories for code management, re-export everything at the crate root or module root:

```rust
// lib.rs or main.rs
pub mod world;

// Flatten the API so users don't navigate deep hierarchies
pub use world::{world_add, world_remove, world_update};
```

### 3. Prefer free functions over "cute" methods

Rust encourages impl blocks, but this creates the same searchability problem as C++ namespaces:

```rust
// Hard to search: which add()? String::add? Vec::add? World::add?
impl World {
    pub fn add(&mut self, e: Entity) { }
}
```

Consider keeping complex operations as prefixed free functions unless the method is truly universal:

```rust
// Better for navigation
pub fn world_add(world: &mut World, e: Entity) { }
```

### 4. Reserve mod for visibility and compilation units

Use modules (`mod`) for:

- Controlling visibility (pub vs pub(crate) vs private)
- Splitting large files into smaller compilation units
- Platform-specific implementations (`#[cfg]`)

Don't use modules to group related functions under a common namespace within your crate.

### 5. Let the crate name handle library conflicts

When publishing a library, the crate name provides the namespace protection. Within your library, avoid defensive prefixes like `mylib_world_add`. Just use `world_add`. The user will import it as:

```rust
use cool_engine::world_add;  // or
use cool_engine as ce;       // ce::world_add
```

This gives users the "import-site namespacing" (via use aliases) without forcing you to navigate `cool_engine::world::entities::add` internally.

## When to break the rule

Use actual modules/namespacing when:

- Writing a library where you genuinely need to prevent name collisions with other libraries (but Rust's crate system handles this)
- Visibility boundaries - hide implementation details in submodules
- Trait implementations - Rust's orphan rules sometimes force module structure