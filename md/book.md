# Bevy Main Terms

- App - The top-level Bevy application. It owns the ECS world and configuration; plugins, resources, states, events, schedules, and systems are registered on it.
- Commands - A system parameter that queues ECS changes for a later synchronization point. It is used to create entities, add or remove components, despawn entities, and trigger events.
- Component - Rust data attached to an entity. Components describe an entity's data and capabilities: for example, `Player`, `Health`, `Velocity`, or `Transform`.
- Entity - A unique identifier for one object in the ECS. An entity stores no data by itself; its attached components determine what it is and what systems can process it.
- Event - A transient message sent to communicate that something occurred, such as an input transition or a collision. Events are not stored on entities.
- init_resource - An App configuration method that inserts a resource with its `Default` implementation when no value of that resource already exists. Repeated calls do not replace an existing value.
- NextState - A Bevy resource used to request a state change. Systems set its next value, and Bevy performs the transition and runs the corresponding enter or exit schedules.
- Observer - A callback registered for a specific event or ECS operation. Bevy invokes it when the event is triggered or the matching operation occurs.
- Plugin - A reusable unit of App configuration. A plugin groups systems, resources, events, states, and initialization so that features can be added or organized consistently.
- Query - A system parameter that selects entities based on their components. It can read components with `&T`, modify them with `&mut T`, and filter matches with `With` or `Without`.
- Resource - A single shared value stored in the World instead of on an entity. A resource is useful for app-wide data such as input, configuration, timing, or the debug UI state.
- States - A Bevy state machine built from a Rust enum. Its active value controls which systems and state-transition schedules run.
- System - A Rust function that Bevy schedules and executes. It uses function parameters such as `Query`, `Res`, `ResMut`, and `Commands` to access ECS data.
- SystemSet - A named group of systems used to organize scheduling. Sets can be ordered relative to other systems or sets to control execution order.
- World - The ECS container that owns all entities, components, resources, events, observers, and the data each system accesses.
