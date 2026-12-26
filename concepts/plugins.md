# Optional plugins for First Light

**Status — deferred.** Keep visual events as the way creators build gameplay. Revisit Ink when a writer can share a short scene that shows where the current dialogue tools get in the way. No plugin API, runtime or release is planned yet.

## Try one conversation

A writer edits the Innkeeper’s story in Inky and exports compiled Ink JSON. In First Light they choose **On Talk → Start Ink Story**, select the story and pick an entry point. Someone building a tavern with **Say** and **Ask yes / no** can keep working exactly as today.

The Innkeeper offers three topics. A player carrying the brass key can ask about the cellar. Following that thread reveals a secret. Ink remembers which topics the player explored. The conversation returns a result to the graph, where an ordinary **Set flag** step makes the secret available to other events. First Light draws the portrait, text and replies and owns inventory, quests and world changes.

Ask the writer for the scene, the facts it needs from the game and what should change after the conversation. If the main obstacle is the number of replies, try a native multi-choice step first.

## What a prototype should prove

If the writer needs to keep authoring in Ink, try [Blade Ink](https://github.com/bladecoder/blade-ink-rs) behind an optional Rust feature in solo Play. Start with one story, one entry point and one result. A compiled-in experiment can test the workflow before we design how creators install plugins.

- Show the right replies with and without the key. Support more than two choices without changing existing yes/no events.
- Keep story progress private to the player. The [encounter engine](../src/rpg_rules/encounter/engine.rs) replays answers while a question is pending. Stage story changes alongside gameplay changes so replay cannot advance a story twice. Cancelling or failing the event must leave both unchanged.
- Finish the conversation, save a [checkpoint](../src/editor/checkpoint.rs), reload and talk again. The Innkeeper should remember the discussion and the graph should see the same flag. Keep the existing restriction on saving during a question.

## When to generalize

If the scene works, let the writer test a revision without rebuilding First Light. Keep the integration specific to Ink until a second extension needs the same capabilities. Then compare a shared interface with separate integrations. Consider WebAssembly if independent distribution matters, after testing portability and execution limits on the target platforms.
