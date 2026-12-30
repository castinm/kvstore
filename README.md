## Simple key-value store
On seperate terminals
- `cargo run -p server` to start the server
- `cargo run -p client` to start the client

The client will give you a prompt to send commands to the server

### Commands
* `set key value` - will add a key to the store with a value
* `get key` - will return the value of the entry with provided key
* `del key` - will delete the entry with provided key
* `keys` - will return  a comma seperated list of keys
* `exists key` - will tell you if a key exists or not
* `clear` - will remove all the set keys
* `expire key ttl` - will set the ttl for the provided key
* `ping` - will simply return 'PONG'

The commands can be in lower or upper case, the rest can be in whatever and its case-sensitive past the command, so `Key` is not the same as `key`.  
**DO NOT** use this anywhere serious, it is a toy project.
