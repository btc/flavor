const path = require('path');
const webpack = require('webpack');




module.exports = {
  mode: 'development',
  plugins: [new webpack.ProgressPlugin()],

  module: {
    rules: []
  },

  devServer: {
    open: true,
    host: 'localhost'
  }
}