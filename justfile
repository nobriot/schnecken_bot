unit_dir := env_var('HOME') / ".config/systemd/user"
config_dir := env_var('HOME') / ".config/schnecken_bot"
state_dir := env_var('HOME') / ".local/state/schnecken_bot"
log := config_dir / "schnecken_bot.log"
units := "schnecken_bot.service schnecken_bot-logrotate.service schnecken_bot-logrotate.timer"

# List the recipes
default:
    @just --list

# Run the tests: all of the workspace by default, or e.g. `just test -p chess <name>`
test *args:
    cargo test {{ if args == "" { "--workspace" } else { args } }}

# Build and install the bot binary to ~/.cargo/bin
install:
    cargo install --path . --locked

# Install/refresh the systemd user units and the logrotate config, and enable them
deploy:
    mkdir -p {{ unit_dir }} {{ config_dir }} {{ state_dir }}
    cd assets && cp {{ units }} {{ unit_dir }}/
    sed "s|@HOME@|$HOME|g" assets/logrotate.conf > {{ config_dir }}/logrotate.conf
    systemctl --user daemon-reload
    systemctl --user enable --now schnecken_bot.service schnecken_bot-logrotate.timer
    loginctl enable-linger "$USER"

# Install a new version and restart the service
update: install restart

# Restart the service (games keep running, like the exit command)
restart:
    systemctl --user restart schnecken_bot

# Stop the service (games keep running, like the exit command)
stop:
    systemctl --user stop schnecken_bot

# Start the service
start:
    systemctl --user start schnecken_bot

# Show the service and log rotation status
status:
    systemctl --user status schnecken_bot schnecken_bot-logrotate.timer

# Follow the colored logs
logs:
    tail -n 100 -F {{ log }}

# Rotate the logs now
rotate:
    /usr/sbin/logrotate --force --state {{ state_dir }}/logrotate.state {{ config_dir }}/logrotate.conf

# Disable and remove the systemd units (keeps the config and the logs)
undeploy:
    -systemctl --user disable --now schnecken_bot.service schnecken_bot-logrotate.timer
    cd {{ unit_dir }} && rm -f {{ units }}
    systemctl --user daemon-reload
