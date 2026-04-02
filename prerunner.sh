#!/bin/bash

echo "Running prerunner script..."
lang=$(echo "$1" | tr '[:upper:]' '[:lower:]')
case "$lang" in
    "java")
        echo "Setting up Java project..."
        cargo run --bin new_java_project
        ;;
    *)
        echo "Language '$lang' is not yet supported by the prerunner script."
        ;;
esac

