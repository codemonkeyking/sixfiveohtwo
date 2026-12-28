// Connects the editor to six -debug, which speaks the Debug Adapter Protocol
// itself (ADR 0192).
const vscode = require("vscode");

const PORT = 4711;

exports.activate = (context) => {
  context.subscriptions.push(
    vscode.debug.registerDebugConfigurationProvider("six", {
      // F5 without a launch.json debugs the file at hand.
      resolveDebugConfiguration(folder, config) {
        if (!config.type && !config.request) {
          return { type: "six", request: "launch", name: "Run this file in six", program: "${file}" };
        }
        return config;
      },
    }),
    vscode.debug.registerDebugAdapterDescriptorFactory("six", {
      createDebugAdapterDescriptor(session) {
        return new vscode.DebugAdapterServer(session.configuration.port || PORT, "127.0.0.1");
      },
    }),
  );
};

exports.deactivate = () => {};
