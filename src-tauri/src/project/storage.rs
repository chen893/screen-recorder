//! Project storage utilities

use crate::events::{Event, MouseButtonEvent, MouseMoveEvent, ScrollEvent};
use crate::events::window::WindowEvent;
use crate::Result;
use std::fs::{File, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::Path;

/// JSONL event writer for streaming events to disk
pub struct EventWriter {
    writer: BufWriter<File>,
}

impl EventWriter {
    /// Create a new event writer for the given file path
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?;
        Ok(EventWriter {
            writer: BufWriter::new(file),
        })
    }

    /// Write a mouse move event
    pub fn write_mouse_move(&mut self, event: &MouseMoveEvent) -> Result<()> {
        let json = serde_json::to_string(event)?;
        writeln!(self.writer, "{}", json)?;
        Ok(())
    }

    /// Write a mouse button event
    pub fn write_mouse_button(&mut self, event: &MouseButtonEvent) -> Result<()> {
        let json = serde_json::to_string(event)?;
        writeln!(self.writer, "{}", json)?;
        Ok(())
    }

    /// Write a scroll event
    pub fn write_scroll(&mut self, event: &ScrollEvent) -> Result<()> {
        let json = serde_json::to_string(event)?;
        writeln!(self.writer, "{}", json)?;
        Ok(())
    }

    /// Write any event
    pub fn write_event(&mut self, event: &Event) -> Result<()> {
        let json = serde_json::to_string(event)?;
        writeln!(self.writer, "{}", json)?;
        Ok(())
    }

    /// Flush the writer
    pub fn flush(&mut self) -> Result<()> {
        self.writer.flush()?;
        Ok(())
    }
}

/// JSONL window event writer
pub struct WindowEventWriter {
    writer: BufWriter<File>,
}

impl WindowEventWriter {
    /// Create a new window event writer
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?;
        Ok(WindowEventWriter {
            writer: BufWriter::new(file),
        })
    }

    /// Write a window event
    pub fn write_event(&mut self, event: &WindowEvent) -> Result<()> {
        let json = serde_json::to_string(event)?;
        writeln!(self.writer, "{}", json)?;
        Ok(())
    }

    /// Flush the writer
    pub fn flush(&mut self) -> Result<()> {
        self.writer.flush()?;
        Ok(())
    }
}

/// Read events from a JSONL file
pub fn read_events<P: AsRef<Path>>(path: P) -> Result<Vec<Event>> {
    let content = std::fs::read_to_string(path)?;
    let mut events = Vec::new();

    for line in content.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let event: Event = serde_json::from_str(line)?;
        events.push(event);
    }

    Ok(events)
}

/// Read window events from a JSONL file
pub fn read_window_events<P: AsRef<Path>>(path: P) -> Result<Vec<WindowEvent>> {
    let content = std::fs::read_to_string(path)?;
    let mut events = Vec::new();

    for line in content.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let event: WindowEvent = serde_json::from_str(line)?;
        events.push(event);
    }

    Ok(events)
}
