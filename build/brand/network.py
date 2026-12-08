"""Language support installs on slow connections."""


def apply(edit, read, write):
    # Node gives each server address 250 ms to answer. On a slow line, where the IPv6 addresses
    # also lead nowhere, every attempt is abandoned and `npm` reports ETIMEDOUT every time.
    edit(
        "crates/node_runtime/src/node_runtime.rs",
        '''    command_env.insert("PATH".into(), env_path.to_string_lossy().into_owned());

''',
        '''    command_env.insert("PATH".into(), env_path.to_string_lossy().into_owned());

    let patient = "--network-family-autoselection-attempt-timeout=5000";
    let node_options = match env::var("NODE_OPTIONS") {
        Ok(own) if !own.is_empty() => format!("{patient} {own}"),
        _ => patient.to_string(),
    };
    command_env.insert("NODE_OPTIONS".into(), node_options);

''',
    )
