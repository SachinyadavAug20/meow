/// Built-in Neovim Tutor content — Lessons 1–7.
///
/// Returns the full tutor text as a `String`. The view layer inserts this
/// into a new buffer and activates it, so the user can read and practice
/// immediately from the Home Screen.
pub fn tutor_text() -> String {
    let mut out = String::new();
    out.push_str(
        "===============================================================================\n",
    );
    out.push_str("                           Interactive Tutor — Lessons 1–7\n");
    out.push_str(
        "===============================================================================\n",
    );
    out.push('\n');
    out.push_str("Welcome to the meow tutor. This is an interactive buffer — you can edit\n");
    out.push_str("text here to practice the commands. Press `q` to quit the tutor and return\n");
    out.push_str("to the Home Screen.\n");
    out.push('\n');
    out.push_str(
        "-------------------------------------------------------------------------------\n",
    );
    out.push_str("Lesson 1: MOVING THE CURSOR\n");
    out.push_str(
        "-------------------------------------------------------------------------------\n",
    );
    out.push('\n');
    out.push_str("Move the cursor using the arrow keys, or the 'h', 'j', 'k', 'l' keys:\n");
    out.push_str("  h  Move left one character\n");
    out.push_str("  j  Move down one line\n");
    out.push_str("  k  Move up one line\n");
    out.push_str("  l  Move right one character\n");
    out.push('\n');
    out.push_str("Practice: move your cursor around this line using h, j, k, l.\n");
    out.push('\n');
    out.push_str(
        "-------------------------------------------------------------------------------\n",
    );
    out.push_str("Lesson 2: ENTERING INSERT MODE\n");
    out.push_str(
        "-------------------------------------------------------------------------------\n",
    );
    out.push('\n');
    out.push_str("To insert text, enter Insert mode by pressing one of:\n");
    out.push_str("  i  Insert before the cursor\n");
    out.push_str("  a  Append after the cursor\n");
    out.push_str("  o  Open a new line below\n");
    out.push_str("  O  Open a new line above\n");
    out.push('\n');
    out.push_str("Press <Esc> to return to Normal mode.\n");
    out.push('\n');
    out.push_str("Practice: press `i`, type some text, then press <Esc>.\n");
    out.push('\n');
    out.push_str(
        "-------------------------------------------------------------------------------\n",
    );
    out.push_str("Lesson 3: DELETING TEXT\n");
    out.push_str(
        "-------------------------------------------------------------------------------\n",
    );
    out.push('\n');
    out.push_str("  x  Delete the character under the cursor\n");
    out.push_str("  dw Delete from cursor to end of word\n");
    out.push_str("  dd Delete the whole line\n");
    out.push('\n');
    out.push_str("Practice: move to the word 'delete' below and press `dw`:\n");
    out.push_str("  Please delete this word from the line.\n");
    out.push('\n');
    out.push_str(
        "-------------------------------------------------------------------------------\n",
    );
    out.push_str("Lesson 4: UNDO AND REDO\n");
    out.push_str(
        "-------------------------------------------------------------------------------\n",
    );
    out.push('\n');
    out.push_str("  u  Undo the last change\n");
    out.push_str("  Ctrl-r  Redo the last undone change\n");
    out.push('\n');
    out.push_str("Practice: delete a word with `dw`, then press `u` to bring it back.\n");
    out.push('\n');
    out.push_str(
        "-------------------------------------------------------------------------------\n",
    );
    out.push_str("Lesson 5: SAVING AND QUITTING\n");
    out.push_str(
        "-------------------------------------------------------------------------------\n",
    );
    out.push('\n');
    out.push_str("  :w  Write (save) the current buffer\n");
    out.push_str("  :q  Quit the editor\n");
    out.push_str("  :wq  Save and quit\n");
    out.push_str("  :q!  Quit without saving\n");
    out.push('\n');
    out.push_str(
        "-------------------------------------------------------------------------------\n",
    );
    out.push_str("Lesson 6: SEARCHING\n");
    out.push_str(
        "-------------------------------------------------------------------------------\n",
    );
    out.push('\n');
    out.push_str("  /pattern  Search forward for `pattern`\n");
    out.push_str("  ?pattern  Search backward for `pattern`\n");
    out.push_str("  n  Jump to next match\n");
    out.push_str("  N  Jump to previous match\n");
    out.push('\n');
    out.push_str("Practice: type `/Lesson` to search for the word Lesson in this document.\n");
    out.push('\n');
    out.push_str(
        "-------------------------------------------------------------------------------\n",
    );
    out.push_str("Lesson 7: VISUAL MODE AND YANKING\n");
    out.push_str(
        "-------------------------------------------------------------------------------\n",
    );
    out.push('\n');
    out.push_str("  v  Enter Visual mode (characterwise)\n");
    out.push_str("  V  Enter Visual mode (linewise)\n");
    out.push_str("  y  Yank (copy) the selection\n");
    out.push_str("  p  Put (paste) after the cursor\n");
    out.push_str("  P  Put (paste) before the cursor\n");
    out.push('\n');
    out.push_str("Practice: move to a word, press `v`, move to select it, then press `y`.\n");
    out.push_str("Move elsewhere and press `p` to paste it.\n");
    out.push('\n');
    out.push_str(
        "-------------------------------------------------------------------------------\n",
    );
    out.push_str("That's it for the tutor! Press `q` to return to the Home Screen.\n");
    out.push_str(
        "===============================================================================\n",
    );
    out
}
