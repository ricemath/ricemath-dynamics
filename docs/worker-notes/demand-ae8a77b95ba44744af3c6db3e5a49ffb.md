Wrote .gitattributes (step 3). macOS runners already macos-15 / macos-15-intel (step 6 done).
Steps 1 and 2 need the shared workflows' inputs; offline, so NEEDS_INPUT.json asks for platform-tests.yml.
Next run: fetch platform-wheels.yml too, write release-ci.yml, replace the wheels job, then steps 4 and 5.
