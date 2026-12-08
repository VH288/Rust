# Unit 12 — Smart pointers

**Prerequisites:** Unit 03 (ownership and borrowing) and Unit 04 (enums, methods, and `match`).

## One owner: `Box<T>`

Run [boxed_expression](src/bin/boxed_expression.rs) from the workspace root:

```sh
cargo run -p rust-unit-12 --bin boxed_expression
```

The program prints `20`. `Number` is a leaf, while `Add` and `Multiply` each own two child expressions. If the children were stored directly as `Expression` fields, the enum would need space for two copies of itself inside itself, with no finite size. Each `Box<Expression>` instead owns a child stored on the heap and has a fixed size regardless of how deep that child goes.

The root `Multiply` has an `Add` on the left and `Number(4)` on the right. `evaluate(&self)` matches each node by borrowing it. A number returns its value; an operation evaluates its two children and combines their results. Rust follows each `Box` to call `evaluate` on the child, so the tree is neither moved nor cloned. The left child evaluates to `5`, and the root multiplies it by `4`.

## Shared ownership and non-owning links

| Type | What the handle does |
|---|---|
| `Rc<T>` | Shares ownership on one thread. Cloning the handle increments a reference count without cloning `T`. |
| `Arc<T>` | Uses an atomic reference count so owners can share data across threads when `T` is `Send` and `Sync`. It does not make a non-thread-safe `T` thread-safe. |
| `Weak<T>` | Points at the same allocation without keeping the value alive. Get one with `Rc::downgrade` or `Arc::downgrade`; `upgrade()` returns `Some` with a strong handle if the value is still alive, or `None` if it has been dropped. |

A strong reference cycle can keep every value in it alive even after the rest of the program lets go. Use a weak link for a back-reference that should not own its target, such as a child pointing to its parent.

## Shared ownership does not grant shared mutation

Cloning an `Rc<T>` gives you another owner, not an exclusive `&mut T`. In single-threaded code, `Rc<RefCell<T>>` combines shared ownership with **interior mutability**: `borrow()` and `borrow_mut()` let you borrow the contents through a shared reference. `RefCell` checks at runtime that there are either multiple shared borrows or one exclusive borrow. It is not a thread-safe solution; see Unit 13 for synchronized mutation with `Mutex`.

**Common mistake:** Keep a `RefCell` read borrow alive while calling `borrow_mut()` on the same cell. That call panics. Finish reading in a smaller scope so the read borrow is dropped before the write borrow starts.

## Cleanup with `Drop`

Rust automatically drops owned values when they go out of scope. The `Drop` trait lets a type run custom cleanup at that point, such as releasing a resource. Dropping the root expression drops its fields, so each `Box` drops its child and frees its allocation. Dropping a strong `Rc` or `Arc` handle decrements its count; only the last strong handle drops the shared value.

## Practice

1. [Add subtraction to the expression tree](questions/01-add-subtraction.md)
2. [Pick an owner for each scenario](questions/02-pick-an-owner.md)

**References:** The Rust Programming Language — [Smart Pointers](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html); standard library — [`Arc`](https://doc.rust-lang.org/std/sync/struct.Arc.html).
