// No replacement finalizer: selected callers invoke actual execute_write,
// which calls the complete actual Context::finish and naturally drops Context.
