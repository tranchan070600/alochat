# Data model

No database migration. Existing account/session formats and profile paths are unchanged.

Release asset: name and download URL from GitHub Releases. Supported names encode product, OS and architecture; Windows x64 installer takes precedence over portable ZIP. Missing compatible assets produce an unavailable status.

Saved update: validated single filename within a newly created temporary directory, exact response bytes, returned absolute path. Filenames must reject separators, parent traversal, colons and unsupported platform names. A failed save must not report installation success.

App update flow: checking → compatible asset available → downloading → saved/manual install required, or actionable error. macOS retains its existing installation flow.
