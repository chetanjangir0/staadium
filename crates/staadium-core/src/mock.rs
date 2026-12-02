//! In-memory mock COM transport for WSL and downstream unit tests.

use std::cell::{Ref, RefCell, RefMut};
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;

use crate::error::{Error, Result};
use crate::transport::{ComObject, ComTransport, ComValue, InvokeArg, InvokeResult};

/// A recorded COM property read or method invocation on a [`MockObject`].
#[derive(Debug, Clone)]
pub struct RecordedCall {
    /// Property or method name.
    pub name: String,
    /// Arguments passed to `invoke` (`None` for `get_property`).
    pub args: Option<Vec<InvokeArg>>,
}

type InvokeHandler = Box<dyn Fn(&[InvokeArg]) -> Result<InvokeResult>>;
type PropertyHandler = Box<dyn Fn(&[InvokeArg]) -> Result<ComValue>>;

enum MockResponder {
    Queue(VecDeque<Result<InvokeResult>>),
    Handler(InvokeHandler),
}

struct MockObjectState {
    label: String,
    properties: BTreeMap<String, Result<ComValue>>,
    indexed_properties: BTreeMap<String, PropertyHandler>,
    methods: BTreeMap<String, MockResponder>,
    creatable_objects: BTreeMap<String, Result<Rc<MockObject>>>,
    calls: Vec<RecordedCall>,
}

/// Scriptable mock [`ComObject`] for testing `staadium-core` and user code without `STAAD.Pro`.
pub struct MockObject {
    state: RefCell<MockObjectState>,
}

impl std::fmt::Debug for MockObject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let label = self
            .state
            .try_borrow()
            .map_or_else(|_| "<borrowed>".to_string(), |s| s.label.clone());
        f.debug_struct("MockObject").field("label", &label).finish()
    }
}

impl MockObject {
    /// Creates a new empty mock COM object with a diagnostic label.
    #[must_use]
    pub fn new(label: impl Into<String>) -> Rc<Self> {
        Rc::new(Self {
            state: RefCell::new(MockObjectState {
                label: label.into(),
                properties: BTreeMap::new(),
                indexed_properties: BTreeMap::new(),
                methods: BTreeMap::new(),
                creatable_objects: BTreeMap::new(),
                calls: Vec::new(),
            }),
        })
    }

    fn borrow_state(&self, operation: &'static str) -> Result<Ref<'_, MockObjectState>> {
        self.state.try_borrow().map_err(|_| Error::Com {
            operation,
            hresult: -1,
            message: "mock object state already mutably borrowed".to_string(),
        })
    }

    fn borrow_state_mut(&self, operation: &'static str) -> Result<RefMut<'_, MockObjectState>> {
        self.state.try_borrow_mut().map_err(|_| Error::Com {
            operation,
            hresult: -1,
            message: "mock object state already borrowed".to_string(),
        })
    }

    /// Registers a property value (e.g. `"Geometry"` returning a sub-object).
    pub fn set_property(&self, name: impl Into<String>, value: Result<ComValue>) -> Result<()> {
        let mut state = self.borrow_state_mut("MockObject::set_property")?;
        state.properties.insert(name.into(), value);
        Ok(())
    }

    /// Registers an indexed/parameterized property handler (e.g. `"Name"` with index arg).
    pub fn set_indexed_property<F>(&self, name: impl Into<String>, handler: F) -> Result<()>
    where
        F: Fn(&[InvokeArg]) -> Result<ComValue> + 'static,
    {
        let mut state = self.borrow_state_mut("MockObject::set_indexed_property")?;
        state
            .indexed_properties
            .insert(name.into(), Box::new(handler));
        Ok(())
    }

    /// Registers a mock object factory response for `ComObject::create_object(prog_id)`.
    pub fn set_creatable_object(
        &self,
        prog_id: impl Into<String>,
        object: Result<Rc<Self>>,
    ) -> Result<()> {
        let mut state = self.borrow_state_mut("MockObject::set_creatable_object")?;
        state.creatable_objects.insert(prog_id.into(), object);
        Ok(())
    }

    /// Enqueues a scripted response for the next call to `name`.
    pub fn push_response(
        &self,
        name: impl Into<String>,
        response: Result<InvokeResult>,
    ) -> Result<()> {
        let mut state = self.borrow_state_mut("MockObject::push_response")?;
        let key = name.into();
        if let Some(MockResponder::Queue(queue)) = state.methods.get_mut(&key) {
            queue.push_back(response);
        } else {
            let mut queue = VecDeque::new();
            queue.push_back(response);
            state.methods.insert(key, MockResponder::Queue(queue));
        }
        Ok(())
    }

    /// Registers a dynamic handler closure for method `name`.
    pub fn set_handler<F>(&self, name: impl Into<String>, handler: F) -> Result<()>
    where
        F: Fn(&[InvokeArg]) -> Result<InvokeResult> + 'static,
    {
        let mut state = self.borrow_state_mut("MockObject::set_handler")?;
        state
            .methods
            .insert(name.into(), MockResponder::Handler(Box::new(handler)));
        Ok(())
    }

    /// Returns a snapshot of all calls recorded on this mock object.
    pub fn calls(&self) -> Result<Vec<RecordedCall>> {
        let state = self.borrow_state("MockObject::calls")?;
        Ok(state.calls.clone())
    }
}

impl ComObject for MockObject {
    fn get_property(&self, name: &str) -> Result<ComValue> {
        let mut state = self.borrow_state_mut("MockObject::get_property")?;
        state.calls.push(RecordedCall {
            name: name.to_string(),
            args: None,
        });
        match state.properties.get(name) {
            Some(Ok(val)) => Ok(val.clone()),
            Some(Err(err)) => Err(err.clone()),
            None => Err(Error::Com {
                operation: "get_property",
                hresult: -2_147_352_570, // DISP_E_UNKNOWNNAME
                message: format!("unknown mock property `{name}` on `{}`", state.label),
            }),
        }
    }

    fn get_property_with_args(&self, name: &str, args: &[InvokeArg]) -> Result<ComValue> {
        let mut state = self.borrow_state_mut("MockObject::get_property_with_args")?;
        state.calls.push(RecordedCall {
            name: name.to_string(),
            args: Some(args.to_vec()),
        });
        if let Some(handler) = state.indexed_properties.get(name) {
            return handler(args);
        }
        if args.is_empty()
            && let Some(val) = state.properties.get(name)
        {
            return val.clone();
        }
        Err(Error::Com {
            operation: "get_property_with_args",
            hresult: -2_147_352_570, // DISP_E_UNKNOWNNAME
            message: format!(
                "unknown mock indexed property `{name}` on `{}`",
                state.label
            ),
        })
    }

    fn invoke(&self, name: &str, args: &[InvokeArg]) -> Result<InvokeResult> {
        let mut state = self.borrow_state_mut("MockObject::invoke")?;
        state.calls.push(RecordedCall {
            name: name.to_string(),
            args: Some(args.to_vec()),
        });
        match state.methods.get_mut(name) {
            Some(MockResponder::Queue(queue)) => queue.pop_front().unwrap_or_else(|| {
                Err(Error::Com {
                    operation: "invoke",
                    hresult: -1,
                    message: format!("no queued mock response left for `{name}`"),
                })
            }),
            Some(MockResponder::Handler(handler)) => handler(args),
            None => Err(Error::Com {
                operation: "invoke",
                hresult: -2_147_352_570, // DISP_E_UNKNOWNNAME
                message: format!("unknown mock method `{name}` on `{}`", state.label),
            }),
        }
    }

    fn create_object(&self, prog_id: &str) -> Result<Rc<dyn ComObject>> {
        let state = self.borrow_state("MockObject::create_object")?;
        match state.creatable_objects.get(prog_id) {
            Some(Ok(obj)) => Ok(Rc::clone(obj) as Rc<dyn ComObject>),
            Some(Err(err)) => Err(err.clone()),
            None => Err(Error::Com {
                operation: "create_object",
                hresult: -2_147_221_005, // CO_E_CLASSSTRING
                message: format!("unregistered mock ProgID `{prog_id}` on `{}`", state.label),
            }),
        }
    }
}

/// Scriptable [`ComTransport`] returning a mock root object.
#[derive(Debug)]
pub struct MockTransport {
    root: Result<Rc<MockObject>>,
    opened_files: RefCell<Vec<String>>,
    creatable_objects: RefCell<BTreeMap<String, Result<Rc<MockObject>>>>,
    running_models: RefCell<BTreeMap<String, Rc<MockObject>>>,
}

impl MockTransport {
    /// Creates a [`MockTransport`] that resolves connections to `root`.
    #[must_use]
    pub fn with_root(root: Rc<MockObject>) -> Self {
        Self {
            root: Ok(root),
            opened_files: RefCell::new(Vec::new()),
            creatable_objects: RefCell::new(BTreeMap::new()),
            running_models: RefCell::new(BTreeMap::new()),
        }
    }

    /// Creates a [`MockTransport`] that fails connection attempts with `err`.
    #[must_use]
    pub fn failing(err: Error) -> Self {
        Self {
            root: Err(err),
            opened_files: RefCell::new(Vec::new()),
            creatable_objects: RefCell::new(BTreeMap::new()),
            running_models: RefCell::new(BTreeMap::new()),
        }
    }

    /// Registers an open `.std` model entry returned by [`ComTransport::running_models`] and
    /// bound by [`ComTransport::connect_model`].
    pub fn register_running_model(
        &self,
        windows_path: impl Into<String>,
        root: Rc<MockObject>,
    ) -> Result<()> {
        let mut guard = self
            .running_models
            .try_borrow_mut()
            .map_err(|_| Error::Com {
                operation: "MockTransport::register_running_model",
                hresult: -1,
                message: "mock state already borrowed".to_string(),
            })?;
        guard.insert(windows_path.into(), root);
        Ok(())
    }

    /// Registers a mock object for [`ComTransport::create_object`].
    pub fn set_creatable_object(
        &self,
        prog_id: impl Into<String>,
        object: Result<Rc<MockObject>>,
    ) -> Result<()> {
        let mut guard = self
            .creatable_objects
            .try_borrow_mut()
            .map_err(|_| Error::Com {
                operation: "MockTransport::set_creatable_object",
                hresult: -1,
                message: "mock state already borrowed".to_string(),
            })?;
        guard.insert(prog_id.into(), object);
        Ok(())
    }

    /// Returns file paths passed to [`ComTransport::open_file`].
    pub fn opened_files(&self) -> Result<Vec<String>> {
        self.opened_files
            .try_borrow()
            .map(|guard| guard.clone())
            .map_err(|_| Error::Com {
                operation: "MockTransport::opened_files",
                hresult: -1,
                message: "mock state already borrowed".to_string(),
            })
    }
}

impl ComTransport for MockTransport {
    fn connect_active(&self) -> Result<Rc<dyn ComObject>> {
        match &self.root {
            Ok(root) => Ok(Rc::clone(root) as Rc<dyn ComObject>),
            Err(err) => Err(err.clone()),
        }
    }

    fn open_file(&self, windows_path: &str) -> Result<Rc<dyn ComObject>> {
        if let Ok(mut guard) = self.opened_files.try_borrow_mut() {
            guard.push(windows_path.to_string());
        }
        self.connect_active()
    }

    fn launch_new(&self) -> Result<Rc<dyn ComObject>> {
        self.connect_active()
    }

    fn create_object(&self, prog_id: &str) -> Result<Rc<dyn ComObject>> {
        let guard = self
            .creatable_objects
            .try_borrow()
            .map_err(|_| Error::Com {
                operation: "MockTransport::create_object",
                hresult: -1,
                message: "mock state already borrowed".to_string(),
            })?;
        match guard.get(prog_id) {
            Some(Ok(obj)) => Ok(Rc::clone(obj) as Rc<dyn ComObject>),
            Some(Err(err)) => Err(err.clone()),
            None => Err(Error::Com {
                operation: "create_object",
                hresult: -2_147_221_005, // CO_E_CLASSSTRING
                message: format!("unregistered mock ProgID `{prog_id}`"),
            }),
        }
    }

    fn running_models(&self) -> Result<Vec<String>> {
        let guard = self.running_models.try_borrow().map_err(|_| Error::Com {
            operation: "MockTransport::running_models",
            hresult: -1,
            message: "mock state already borrowed".to_string(),
        })?;
        let mut paths: Vec<String> = guard.keys().cloned().collect();
        paths.sort_by_key(|p| p.to_ascii_lowercase());
        Ok(paths)
    }

    fn connect_model(&self, windows_path: &str) -> Result<Rc<dyn ComObject>> {
        let guard = self.running_models.try_borrow().map_err(|_| Error::Com {
            operation: "MockTransport::connect_model",
            hresult: -1,
            message: "mock state already borrowed".to_string(),
        })?;
        let target = normalize_mock_path(windows_path);
        for (path, obj) in &*guard {
            if normalize_mock_path(path) == target {
                return Ok(Rc::clone(obj) as Rc<dyn ComObject>);
            }
        }
        Err(Error::StaadNotRunning)
    }
}

fn normalize_mock_path(path: &str) -> String {
    path.trim().replace('/', "\\").to_ascii_lowercase()
}
