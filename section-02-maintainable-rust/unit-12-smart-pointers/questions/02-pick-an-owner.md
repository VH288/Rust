# Pick an owner for each scenario

Choose a standard-library smart pointer for each of these links and justify your choice:

1. A link from a node to its child in a tree where each child has exactly one owner.
2. A handle to immutable settings shared by several threads, each of which can keep the settings alive independently.
3. A back-reference in a single-threaded graph whose nodes are managed by `Rc`. The back-reference must not keep its target alive.

**Check:** For each choice, say who keeps the value alive and what happens when the last owner is dropped. For the back-reference, also predict what trying to access the target returns after it has been dropped.
