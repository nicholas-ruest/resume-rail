using Workerd = import "./node_modules/workerd/workerd.capnp";

const config :Workerd.Config = (
  services = [
    (name = "assets", disk = (path = "dist", writable = false))
  ],
  sockets = [
    (name = "http", address = "127.0.0.1:8787", http = (), service = "assets")
  ]
);

