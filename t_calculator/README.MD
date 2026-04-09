# t_calculator

**[ru version](./README_RU.MD)**

## The preface

In order to make a tui calculator, I wanted to come up with an interesting logic for the calculator itself, I came up
with what would be a list of usage history (is it possible to make a separate temp file in which records would be stored
so that the application would not be session-based🤔?)+ practice
writing code in rust after rustlings

## Content

In general, what is it [writing](./src/main.rs) and fed Gemeni with prompt:

> I want you to look at this code like a signor and tell me what could be improved or redone/simplified?

### **Answer:**

As a "signor", I note that your code has become much cleaner: using "f32" in the structure and getting rid of unnecessary
`to_string()` are the correct steps.

However, Rust has several idiomatic approaches that will make this code more reliable, extensible, and
"professional." Here are the main points for refactoring:

1. Use `Enum` instead of `char` for actions
   Using the symbol `(+, -)` is working with "raw" data. In Rust, enumerations (`enum`) are ideal for such things. This allows you to remove the calculation logic from the `main`.

2. Division of Responsibility (SoC)
   Now the `main` does everything: reads the input, parses, counts and stores the history. It's better to break it down into logical blocks.

3. Error handling
   Instead of `unwrap_or('?')` or `else { continue }` in difficult conditions, it is better to use functions that return `Option` or `Result`.

#### [AI code](./src/main_senior.rs)

What exactly became "professional."?:

1. `.map(|s|s.trim()).collect()`: We immediately clear all parts of the input from spaces. This eliminates the need to write `.trim()` ten times throughout the code.

2. Using `?` (syntactic sugar for `Option`): In the `parse_and_calculate` function, we use `.ok()?`. This means: "if there is an error, return `None` from the entire function right now." This gets rid of the huge `match` constructs.

3. Logic inside the 'Enum': Now, if you want to add exponentiation (`^`), you will only need to add an option to the `Action', and the compiler will tell you where it is missing (thanks to `match`).

4. Output formatting: `{:.2}` in `println!` will limit the output to two decimal places so that `3.33333333` does not break the console.

5. Transfer by reference: The `show_history` function accepts `&[HistoryTemp]` (slice). This is more efficient than transferring the entire vector, since the function is not going to change or move it.

## Output

It really turns out to be a conspiracy, but I'll say in my defense that I haven't thought about (SoC) since zero, and I wrote the code without much thought on the principle of the main thing that works.