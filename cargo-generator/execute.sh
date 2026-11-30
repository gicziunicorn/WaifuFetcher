source ./venv/bin/activate && \
python3 flatpak-cargo-generator.py ../Cargo.lock -o ../package/cargo-sources.json && \
deactivate