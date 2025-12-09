use std::rc::{Rc, Weak};
use std::cell::RefCell;

/*
Rc<T> - Allows multiple parts of the program to share ownership of a value, and the value is only dropped when all strong references go
    out of scope.
RefCell<T> - Allows mutation of data even when it’s wrapped in an immutable reference.
Weak<T> - A non-owning reference to an Rc<T>. It doesn’t count toward the strong reference count, so it prevents reference cycles,
    which can cause memory leaks.
Rc<RefCell<Person>> - This is important for the 'new' method implimented on 'Person'. Wrapping this around our instances of 'Person'
    allow for multiple other instances of 'Person' to hold references to it without taking ownership. It's important for a family tree
    where a parent can have many children and a child can have many parents.
*/

struct Person {
    name: String,
    parents: Vec<Weak<RefCell<Person>>>,
    children: Vec<Rc<RefCell<Person>>>,
}

impl Person {
    // Function to create instances of 'Person'
    fn new(name: &str) -> Rc<RefCell<Person>> {
        Rc::new(RefCell::new(Self {
            name: name.to_string(),
            parents: Vec::new(),
            children: Vec::new(),
        }))
    }

    fn add_child(parent: &Rc<RefCell<Person>>, child: &Rc<RefCell<Person>>) {

        // '.borrow_mut()' temporarily gives mutable access to the inner 'Person'
        // '.clone()' adds to the strong reference count of the child, now the parent shares ownership
        // Temporarily access immutable 'parent'(instance of 'Person'), mutably, to mutate 'children' vec by adding/pushing a clone of 'child'
        parent.borrow_mut().children.push(child.clone());

        // 'Rc::downgrade(parent)' will convert the strong Rc into a weak Rc/pointer
        // Temporarily access immutable 'child'(instance of 'Person'), mutably, to mutate 'parents' vec by adding/pushing a weak count of 'parent'
        child.borrow_mut().parents.push(Rc::downgrade(parent));
    }
}

fn print_ancestors(child: &Rc<RefCell<Person>>) {
    // Borrow 'child'(instance of 'Person') temporarily to print and reference in this scope
    let child_borrow = child.borrow();
    println!("Child: {}", child_borrow.name);

    // Look for parents
    // For each weak reference count of 'parent'(Person) instance in field 'parents' of borrowed child(Person) instance, upgrade that weak reference to a
    //     strong reference of 'parent' so we can borrow 'parent'(Person) instance to print that parent's name
    for parent_weak in &child_borrow.parents {
        if let Some(parent_rc) = parent_weak.upgrade() {
            let parent = parent_rc.borrow();
            println!("  Parent: {}", parent.name);

            // Now look for grandparents for each parent
            // For each weak reference count of "grandparent" in field 'parents' of borrowed parent(Person) instance, upgrade that weak
            //     reference to a strong reference of "grandparent" so we can borrow "Grandparent" to print that grandparent's name. This 
            //     is technically just a replica of the previous for loop, however here we get "the parents of parent", maybe this could
            //     be done recursively to get all ancestors?
            for grandparent_weak in &parent.parents {
                if let Some(grandparent_rc) = grandparent_weak.upgrade() {
                    let grandparent = grandparent_rc.borrow();
                    println!("      Grandparent: {}", grandparent.name);
                }
            }
        }
    }
}

fn main() {

    // Define me, my siblings, parents, grandparents, aunts, and uncles
    let kyle = Person::new("Kyle Riegel");
    let connor = Person::new("Connor Riegel");
    let catherine = Person::new("Catherine Riegel");
    let kevin = Person::new("Kevin Riegel");
    let glen = Person::new("Glen Riegel");
    let sharon = Person::new("Sharon Riegel");
    let diane = Person::new("Diane Lapp");
    let chauncey = Person::new("Chauncey Lapp");
    let david = Person::new("David Lapp");
    let debbie = Person::new("Debbie Honas");
    let paulette = Person::new("Paulette Kroeger");
    let glenda = Person::new("Glenda Ford");
    let aaron = Person::new("Aaron Riegel");
    let rick = Person::new("Rick Ford");
    let bob = Person::new("Bob Honas");
    let stacey = Person::new("Stacey Riegel");
    let jeff = Person::new("Jeff Kroeger");
    //let kyle = Person::new("Kyle Riegel");
    let jace = Person::new("Jace Riegel");
    let zach = Person::new("Zach Riegel");
    let nick = Person::new("Nick Riegel");
    let mason = Person::new("Mason Ford");
    let tyler = Person::new("Tyler Ford");
    let brianna = Person::new("Brianna Rains");
    let alicia = Person::new("Alicia Jachetta");
    let liz = Person::new("Liz Shay");
    let katie = Person::new("Katie Samson");
    let rylan = Person::new("Rylan Rains");
    let ridge = Person::new("Ridge Rains");
    let dane = Person::new("Dane Shay");
    let ronan = Person::new("Ronan Shay");
    let mackenzie = Person::new("Mackenzie Rezmerski");
    //let kyle = Person::new("Kyle Riegel");
    //let kyle = Person::new("Kyle Riegel");

    // Get me, my siblings, parents, grandparents, aunts, and uncles
    Person::add_child(&catherine, &kyle);
    Person::add_child(&kevin, &kyle);
    Person::add_child(&catherine, &connor);
    Person::add_child(&kevin, &connor);
    Person::add_child(&glen, &kevin);
    Person::add_child(&sharon, &kevin);
    Person::add_child(&glen, &debbie);
    Person::add_child(&sharon, &debbie);
    Person::add_child(&glen, &paulette);
    Person::add_child(&sharon, &paulette);
    Person::add_child(&glen, &glenda);
    Person::add_child(&sharon, &glenda);
    Person::add_child(&glen, &aaron);
    Person::add_child(&sharon, &aaron);
    Person::add_child(&diane, &catherine);
    Person::add_child(&chauncey, &catherine);
    Person::add_child(&diane, &david);
    Person::add_child(&chauncey, &david);

    print_ancestors(&kyle)
    
}