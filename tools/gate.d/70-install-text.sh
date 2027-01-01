#!/usr/bin/env bash
step "Install texts: no user page says a package is absent from a registry"
python3 -I tools/check_install_text.py --self-test
python3 -I tools/check_install_text.py
