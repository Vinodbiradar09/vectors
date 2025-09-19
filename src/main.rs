#[derive(Debug)]
enum SpreadSheetCell {
    Int(i32),
    String(String),
    Float(f64),
}

fn main() {
    println!("Hello, world!");

    // vectors allows us to store more than one value in a single data structure this puts all the values next to each other in memory here the values are stored in the contingous 
    // lets create a new vector 

    let mut v1: Vec<i32> = Vec::new(); // this is the way to create the new vector now what is the difference between the macro vec!
    // see when we use the Vec::new() here we are telling that the we don't know the value inside the vector how many they will be

    // here we don't know the initial values and we have to create a vector so the reason it will be difficult to annotate the type here 
    v1.push(10);
    v1.push(20);
    v1.push(30);

    println!("the vector 1 is {:?}" , v1); 

    // we will create the another type of the vector which is the vec! macro 

    let mut v2: Vec<i32> = vec![10 , 20 , 30 , 40 , 50 ]; // this the vector macro here the differences is we know that the some stating values of the vector so we use the vec! macro so this will be very helpfull and we don't need to anonotate the type here  
    v2.push(500);
    v2.push(1000);
    println!("the v2 is {:?}" , v2); //


    // one of the best example for the difference between both the vectors
    // case 1 :- we don't know the data in the advance 
    // here based on the user we will push the permission to the vec array 
    // here based on the user the vector is returned we don't know the what is the type at starting only
    let user: &'static str = "vinod";
    let perm = get_user_permissions(user);
    println!("the perm is {:?}" ,perm);

    // case 2 we know the values in the vec! at starting only
    let roles = get_roles();
    println!("the roles is {:?}" , roles);

    // pop in the vector 
    let mut vec3 = Vec::new();
    vec3.push(25);
    vec3.push(50);
    vec3.push(75);
    vec3.push(100); // when we push the element at last will be pushed

    println!(" the vector  v3 is :{:?}" , vec3);
    vec3.pop();
    println!("the vector v3 after poping is :{:?}" ,vec3);// the last element will be poped 

    let zeros: Vec<i32> = vec![0;10];
    println!("the 10 zero's in the vector zero {:?} and length is {:?} and capacity is {:?}" , zeros , zeros.len() , zeros.capacity());

    // if we want to allocate the 100 values for the vector in the heap memory then we have to use 
    let capacity_100: Vec<i32>  = Vec::with_capacity(100); // here we are allocating the values in continue in the heap memory 
    println!("len and capacity is {}  c{}" , capacity_100.len() , capacity_100.capacity());
    // it will give the len is 0 and the capacity of 100

    // how to access the elements of the vector or how to read the elements of it 
    // there are two options one is via indexing and another one is via get method
    //                             0.    1.    2.    3.    4
    let read_vec = vec![100 , 200 , 300 , 400 , 500];
    let third_value = read_vec[2];
    println!("the third value is :{}" , third_value);
    // let accessing_outof_index = read_vec[20];
    // println!("accessing the out of bond elements : {}" , accessing_outof_index);

    // thread 'main' panicked at src/main.rs:62:41:
    // index out of bounds: the len is 5 but the index is 20 we get the panick here 

    // now we will see through accessing via get 
    // make sure that the get method always returns the optional becoz it does not know whethere the user is accessing the element out of bond or not 
    let get_access: Option<&i32> = read_vec.get(3);
    let get_access_2: Option<&i32> = read_vec.get(10);
    println!("get access one is :{:?}" , get_access); // get access one is :Some(400)
    println!("get access two is :{:?}" , get_access_2); // get access two is :None
    // so returns the Some and None format like match does

    let get_access_3: &i32 = match read_vec.get(2){
        Some(value) => {
            println!("yeah the value is in the bounds {:?}" , &value);
            &value
        },
        None => {
            println!("you are accessing out of bounds");
            &-1
        }
    }; 

    println!("get access 3 is :{:?}" , get_access_3);

    // this way we can handle the accessing in the vec 

    // little discussion about the ownership and borrowing references here 


    let mut ownership = vec![String::from("vinod")]; // for now we have zero index and the memory allocations is in the heap 

    ownership.push(String::from("harkirat"));
    ownership.push(String::from("piyush"));
    ownership.push(String::from("skanda"));

    println!("the ownership vector is {:?}" , ownership);
    // now we will try to transfer the ownership 

    // let transfer_ownership_index_3 = ownership[2]; // it will not allow to move the ownership instead of it suggest me to clone this if performance cost is acceptable 

    // let complete_vec_transfer = ownership;
    // println!("after moving the value we are trying to access : {:?}" , ownership); it throws the error 

    // access the vec! using the get method in the if let syntax
    let new_vec = vec![1000 , 2000 , 3000 , 4000];

    if let Some(v) =  new_vec.get(3) {
        println!("the accessed value is {}" , v);
    }

    // passing the references in the vectors

    let mut passing_reference_vec =  vec![String::from("vinod")];
    passing_reference_vec.push(String::from("harkirat"));
    passing_reference_vec.push(String::from("piyush"));
    passing_reference_vec.push(String::from("skanda"));

    let refrence: &mut String = &mut passing_reference_vec[2]; // here we are taking reference instead of passing the ownership
    refrence.push_str("dev");

    println!("the main vector is :{:?}" , passing_reference_vec);

    // cool and very very important NOTE 

    // the rust borrow checker does not allows us if we have a reference of the vector and we can't mutate the vector of this it will give the error 

    // why suppose we have a vector called v1 [ 10 , 20 , 30 , 40 ];
    // here we have a reference of the let ans =  &v1[1]; which is 20 
    // now we try to mutate the vector it will throw the error why 
    // think how the vector and the heap memory works the heap memory is growable means it can grow and shrink also and when we try to allocate or push the new values then if there is not memory in the heap it tries to allocate the new memory location if the new memory location is updated then the ans variable will hold the dangaling or invalid reference so it will throw the error 

    let mut  vector1 = vec![String::from("go lang")];
    vector1.push(String::from("rust"));
    vector1.push(String::from("typescript"));

    let rust = &vector1[1];
    // vector1.push(String::from("node.js")); // cannot borrow `vector1` as mutable because it is also borrowed as immutable mutable borrow occurs here
    // it throws the error here 

    // why should a first reference of the element might worry of updating the vector at the last when we try to push the new value if the memmory is not available in the heap then it might to realloate the vector to new place and store the memory referece but it won't get updated in the rust variable

    println!("rust is {}" , rust);


    // iterating the values in the vector 

    // if we want to access all the elements in the vector we can use the for loop 

    let iter_vector = vec![10 , 20 , 30 , 40 , 50];

    for v in &iter_vector{ // here we are borrowing not giving the ownership
        println!("the values are :{}" , v);
    }
    
    // now we will see passing the mutable references
    let mut iter_vector_2  = vec![1 , 2 , 3 , 4 , 5];
    for v in &mut iter_vector_2{
        println!("the original values are {}" ,v);
        *v = *v + 10 // here we are dereferencing the vector values 
        // here we are doing har value ko dereference karo and mutate it 
        // shorthand *v += 10
    }
    println!("the vector after dereferencing is :{:?}" , iter_vector_2);
    // why we need to defrence it think 
    // we have a vector [1 , 2 , 3 , 4 , 5]; and memory location is 0xff1 0xff2 0xff3 0xff4 these are memory location and for the v we are giving the mutable reference means the memory address is shared right if we don't reference it then we will endup multiplying the address here
    // the vector after dereferencing is :[11, 12, 13, 14, 15] output 

    // now we check the how address will be stored 

    let mut iter_vector_3 = vec![10 , 20 , 30 , 40 , 50];
    for vin in &mut iter_vector_3 {
        println!("the value is {} and the address is {:p}" , vin , vin);
    }
    // the value is 10 and the address is 0x131e06770
    // the value is 20 and the address is 0x131e06774
    // the value is 30 and the address is 0x131e06778
    // the value is 40 and the address is 0x131e0677c 
    // the value is 50 and the address is 0x131e06780

    // these are the actually memory address of these values in the vector

    // & is for the reference and * is for the dereference 

    // using an enum to store the multiple types
    // see for now the vector can store the only one type if you want to store the multiple types then you can use the enums for these 

    // here we are creating the vector that can store the multiple types 
    let multiple_data_types = vec![SpreadSheetCell::Int(30) , SpreadSheetCell::String(String::from("vinod")) , SpreadSheetCell::String(String::from("shambavi")) , SpreadSheetCell::Float(7.5) , SpreadSheetCell::Float(9.2)];

    println!("the multiple data type array is {:#?}" , multiple_data_types);
//     the multiple data type array is [
//     Int(
//         30,
//     ),
//     String(
//         "vinod",
//     ),
//     String(
//         "shambavi",
//     ),
//     Float(
//         7.5,
//     ),
//     Float(
//         9.2,
//     ),
// ] this will be the output

// now we will try to access the Int number and names

let name_number = match multiple_data_types.get(2) {
    Some(SpreadSheetCell::Int(value)) => {
        println!("the number is {}" , value);
    },
    Some(SpreadSheetCell::String(value ))=>{
        println!("the name is {}" , value);
    },
    Some(SpreadSheetCell::Float(value))=>{
        println!("the cgpa is {}" , value);
    },
    None => println!("Error")
};

 println!("name and number is {:?}" , name_number); 


 // we will discuss some methods of the vectors 
 // 1. push we know pushes the element at end 
 // 2.pop we lnow pop's the element at end 

 let mut  vec_methods = vec![10 , 20 , 30 , 40 , 50 , 60];
    vec_methods.push(70);
    println!("after pushing {:?}" , vec_methods);
    vec_methods.pop();
    println!("after poping {:?}" , vec_methods);

//3.insert allows to insert the value we have to specify the index and value
 vec_methods.insert(3, 500);  // here the first parameter is index and second is the value 
 println!("vector after inserting at the 3rd index {:?}" ,vec_methods); 

// 4. remove the value from the specific index 
vec_methods.remove(5);
println!("after removing the element of 5th index {:?}" , vec_methods);

// 5 extend(iter) extending the vector
vec_methods.extend([99 , 69 , 89]); // basically pushes at the last
println!("after extend the vector{:?}" , vec_methods);

// 6. append two vectors to one vector 

let mut append_1 = vec![10 , 20 , 30 ];
let mut append_2 = vec![40 , 50 , 60];
append_1.append(&mut append_2); // here we are appending the append_2 to append_1 

println!("the append_1 is {:?} and append_2 is {:?}" , append_1 , append_2);

// 7 truncate(n) here we have to give the value and it reduces the vector to that's much

append_1.truncate(3);
println!("after truncating the vector {:?}" , append_1); // [10, 20, 30, 40, 50, 60] see this is of 6 elements now we are truncating it to 3 elements

// 8 split_off based on the index it splits the vector 

let mut split_1 = vec![1 , 2 , 3, 4, 5];
let split_2 = split_1.split_off(3); // the vector was off five elements we split it off by 3
println!("after splitting the vectors 1 {:?}  2{:?}" , split_1 , split_2);

let mut v_sort = vec![5, 3, 1, 4, 2];
v_sort.sort();
println!("{:?}", v_sort);
}

 fn get_user_permissions( user : &str) -> Vec<String>{
        let mut permissions = Vec::new();
        if user == "vinod" { 
            permissions.push("read".to_string());
            permissions.push("write".to_string());
        } else {
            permissions.push("read".to_string());
        }

        permissions
}

fn get_roles() -> Vec<&'static str>{
    vec!["admin" , "super-admin" , "user"]
}

// today we will discuss about the vectors 
// what are the vectors 
// vectors like arrays built has we know that the array's not growable and shrinkable but vectors are growable and shrinkable but the datatypes must be same in the vector's unlike array's the size must be not knowed at runtime becoz these are growable and shrinkable and these are stored in the heap
// okay there are two types of defining the vectors one is initialize the Vec and another one is create a vec![] for the vector 
// what are these and how do they are diffrent ?

// how the vectors are stored in the memory 

// when we create the vector first it allocates the memory in the heap that the address or the pointer to it's is stored in the stack when we wan't to access the vec elements then it first goes to the stack and follows the reference stored in the stack 

// Stack:
// ┌──────────────────────────┐
// │ v: Vec { ptr: 0xABC,     │  // pointer to heap buffer
// │          len: 3,         │
// │          cap: 4 }        │
// └──────────────────────────┘

// Heap @ 0xABC:
// ┌──────┬──────┬──────┐
// │  1   │  2   │  3   │   (contiguous)
// └──────┴──────┴──────┘

// and this is common whenever the vector goes out of the scope the values are dropped basic ownership rules apply to this also 
