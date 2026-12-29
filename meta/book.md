# Bevy Main Terms

- App - The top-level Bevy application that registers plugins, resources, states, events, schedules, and systems.
- Commands - A system parameter used to queue entity creation, component changes, despawning, and event triggers.
- Component - Rust data attached to an entity to describe what that entity is or has.
- Entity - A unique ECS identifier for one game object, such as a player, enemy, bullet, or wall.
- Event - A transient message that communicates that something happened and should be processed.
- init_resource - Initializes a resource in the World with its `Default` value if it has not already been inserted.
- NextState - A resource used to request a transition to another Bevy state.
- Observer - A callback that reacts directly to a specific Bevy event or ECS operation.
- Plugin - A reusable unit that adds systems, resources, events, states, or other configuration to an App.
- Query - A system parameter that finds entities and provides immutable or mutable access to selected components.
- Resource - A single shared value stored in the World rather than attached to one entity.
- States - An enum-based state machine that determines which systems and state-transition systems are active.
- System - A Rust function that reads or changes ECS data and is executed by a Bevy schedule.
- SystemSet - A named group of systems used to define scheduling and execution-order relationships.
- World - The ECS container that stores entities, components, resources, events, and observers.
