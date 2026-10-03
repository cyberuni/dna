**brain storming**
#Source Control

DCVS and CVS is not really solving the problem. It provides a way for you to work that is more convenience in one way or the other.

Why do you need source control?
* Persist history/changes
* Get a previous working version of the software
* Blame on someone who write bad code.
* Serve as an integration hub.

#DNA's Solution
* `file` is a `datum`.
  * history are perserved per datum (and preserved as whole, as in git).
* `repository` is a `context`.
* `changeset` is a `relational datum` between the `user` and a set of `datums`. It contains description to describe why the change is made.
* `branch` is a `tag` pointing to a particular time (can point to a particular `changeset` as `changeset` has timestamp, just like in git) for a specific `repository`.
* Each `user` view is a working copy.
* 
* When you split a `repository` to two, the original `repository` still contains the new `repository` (like in a git-subtree).
