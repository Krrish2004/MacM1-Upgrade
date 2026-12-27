M1 Air • 0.1.1 local development candidate
This image is ad-hoc signed. It is not a notarized public release.
Run from Terminal as the logged-in desktop user on a MacBook Air M1, build 26C91.

Preview    /Volumes/M1Air/m1-air plan
Guide      /Volumes/M1Air/m1-air apply
No prompts /Volumes/M1Air/m1-air apply -y
Review     /Volumes/M1Air/m1-air status
Restore    /Volumes/M1Air/m1-air undo
Details    /Volumes/M1Air/m1-air --help

If macOS mounted this volume with a different name, use that path.
Only the Dock pair can be changed automatically. The seven other steps are
optional and require user action. No admin access, downloads or installs.
Keep ~/Library/Application Support/M1Air/v1 for recovery between runs.
Do not remove another checkout's legacy marker. Review previous changes
before applying this profile. No battery warning or processor limit changes.

Run doctor and check supported_candidate, check_probe and scale_probe are true.
A legacy marker in the current directory skips Dock apply and undo. Review
status even after exit 0. If a Dock reload is pending, retry the same command
or log in again. Only the original legacy checkout should undo legacy changes.
