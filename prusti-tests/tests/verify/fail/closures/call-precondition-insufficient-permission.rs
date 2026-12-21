// A call to a closure returns an insufficient-permission error rather than a
// failing `assertion.false`, because the closure's contract only carries the
// captured places. The error kind is `call.precondition:insufficient.permission`
// while the handler is registered for `call.precondition`, so without a fallback
// to the label the error cannot be backtranslated and is reported as an internal
// error instead of the failing precondition (issue #1677).

use prusti_contracts::*;

fn mk() -> impl Fn() -> u32 {
    || 3
}

fn call() {
    let f = mk();
    let _r = f(); //~ERROR: precondition might not hold
}

fn main() {}
