use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, rc::Retained, sel,
};
use objc2_app_kit::{NSApplication, NSEventModifierFlags, NSMenu, NSMenuItem};
use objc2_foundation::{NSObject, NSString};
use winit::event_loop::EventLoopProxy;

use eldiron_first_light::editor::{TITLE, menu::GROUPS};

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = EventLoopProxy<(char,bool)>]
    pub(super) struct EditorMenuTarget;

    impl EditorMenuTarget {
        #[unsafe(method(firstLightQuit:))]
        fn quit(&self, _sender: &NSMenuItem) {
            let _ = self.ivars().send_event(('q',false));
        }

        #[unsafe(method(firstLightCommand:))]
        fn editor_command(&self, sender: &NSMenuItem) {
            if let Some(command) = GROUPS.iter().flat_map(|(_,items)| *items).nth(sender.tag() as usize) {
                let _ = self.ivars().send_event((command.key,command.shift));
            }
        }
    }
);

pub(super) struct EditorMenu {
    // NSMenuItem holds a weak reference to the target.
    _target: Retained<EditorMenuTarget>,
}

pub(super) fn attach(proxy: EventLoopProxy<(char, bool)>) -> Option<EditorMenu> {
    let mtm = MainThreadMarker::new()?;
    let app = NSApplication::sharedApplication(mtm);
    let main = app.mainMenu()?;
    let target: Retained<EditorMenuTarget> =
        unsafe { msg_send![super(mtm.alloc().set_ivars(proxy)), init] };
    if let Some(item) = main.itemAtIndex(0) {
        let title = NSString::from_str(TITLE);
        item.setTitle(&title);
        if let Some(menu) = item.submenu() {
            menu.setTitle(&title);
            for index in 0..menu.numberOfItems() {
                if let Some(item) = menu.itemAtIndex(index)
                    && item.action() == Some(sel!(terminate:))
                {
                    unsafe {
                        item.setAction(Some(sel!(firstLightQuit:)));
                        item.setTarget(Some(&target));
                    }
                    break;
                }
            }
        }
    }
    let mut command_index = 0;
    for (index, (name, items)) in GROUPS.iter().enumerate() {
        let name = NSString::from_str(name);
        let menu = NSMenu::initWithTitle(mtm.alloc(), &name);
        for command in *items {
            if command.separator_before {
                menu.addItem(&NSMenuItem::separatorItem(mtm));
            }
            let key = command.key.to_string();
            let item = unsafe {
                NSMenuItem::initWithTitle_action_keyEquivalent(
                    mtm.alloc(),
                    &NSString::from_str(command.title),
                    Some(sel!(firstLightCommand:)),
                    &NSString::from_str(&key),
                )
            };
            item.setTag(command_index);
            command_index += 1;
            let mut modifiers = NSEventModifierFlags::empty();
            modifiers.set(NSEventModifierFlags::Command, true);
            modifiers.set(NSEventModifierFlags::Shift, command.shift);
            item.setKeyEquivalentModifierMask(modifiers);
            unsafe { item.setTarget(Some(&target)) };
            menu.addItem(&item);
        }
        let header = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                mtm.alloc(),
                &name,
                None,
                &NSString::from_str(""),
            )
        };
        header.setSubmenu(Some(&menu));
        main.insertItem_atIndex(&header, main.numberOfItems().min(index as isize + 1));
    }
    Some(EditorMenu { _target: target })
}
