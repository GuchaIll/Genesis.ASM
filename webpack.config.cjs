// Webpack config for running the React UI as a plain local web deployment,
// without the Tauri/Bevy runtime.
//
// The key piece is the `@tauri-apps/api/core` alias below: it maps the Tauri
// `invoke()` bridge to a JS mock (src/tauri-mock/core.ts) that ports the Rust
// `#[tauri::command]` handlers. This mirrors, on the web side, the command
// mapping that `src-tauri/src/tauri_plugin.rs` + `bevy.rs` provide in Tauri.
//
//   yarn web        -> dev server at http://localhost:1430
//   yarn build:web  -> production bundle in dist-web/

const path = require("path");
const HtmlWebpackPlugin = require("html-webpack-plugin");

module.exports = (_env, argv) => {
  const isProduction = argv.mode === "production";

  return {
    mode: isProduction ? "production" : "development",
    entry: path.resolve(__dirname, "src/main.tsx"),
    devtool: isProduction ? "source-map" : "eval-source-map",

    output: {
      path: path.resolve(__dirname, "dist-web"),
      filename: "assets/[name].[contenthash].js",
      assetModuleFilename: "assets/[hash][ext][query]",
      publicPath: "/",
      clean: true,
    },

    resolve: {
      extensions: [".tsx", ".ts", ".jsx", ".js"],
      alias: {
        // Map the Tauri invoke bridge to the browser mock for local deployment.
        "@tauri-apps/api/core": path.resolve(__dirname, "src/tauri-mock/core.ts"),
      },
    },

    module: {
      rules: [
        {
          test: /\.[jt]sx?$/,
          exclude: /node_modules/,
          use: {
            loader: "babel-loader",
            options: {
              presets: [
                ["@babel/preset-env", { targets: "defaults" }],
                ["@babel/preset-react", { runtime: "automatic" }],
                "@babel/preset-typescript",
              ],
            },
          },
        },
        {
          test: /\.css$/,
          use: ["style-loader", "css-loader"],
        },
        {
          test: /\.(png|jpe?g|gif|webp|svg)$/,
          type: "asset/resource",
        },
      ],
    },

    plugins: [
      new HtmlWebpackPlugin({
        template: path.resolve(__dirname, "webpack.html"),
        inject: "body",
      }),
    ],

    devServer: {
      static: { directory: path.resolve(__dirname, "public") },
      port: 1430,
      hot: true,
      open: true,
      historyApiFallback: true,
    },

    performance: { hints: false },
  };
};
