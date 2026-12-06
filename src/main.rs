mod functional;
mod gang_of_four;
mod stability;

fn main() {
    println!("=== Functional ===");
    functional::options::demo();
    functional::composition::demo();
    functional::currying::demo();
    functional::functor::demo();
    functional::applicative::demo();
    functional::memoization::demo();
    functional::promise::demo();

    println!("=== Creational ===");
    gang_of_four::creational::singleton::demo();
    gang_of_four::creational::prototype::demo();
    gang_of_four::creational::factory_method::demo();
    gang_of_four::creational::factory::demo();
    gang_of_four::creational::abstract_factory::demo();
    gang_of_four::creational::builder::demo();
    gang_of_four::creational::object_pool::demo();
    gang_of_four::creational::lazy_initialization::demo();

    println!("=== Structural ===");
    gang_of_four::structural::adapter::demo();
    gang_of_four::structural::bridge::demo();
    gang_of_four::structural::composite::demo();
    gang_of_four::structural::decorator::demo();
    gang_of_four::structural::facade::demo();
    gang_of_four::structural::flyweight::demo();
    gang_of_four::structural::proxy::demo();

    println!("=== Behavioral ===");
    gang_of_four::bihavioral::chain_of_responsibility::demo();
    gang_of_four::bihavioral::command::demo();
    gang_of_four::bihavioral::interpreter::demo();
    gang_of_four::bihavioral::iterator::demo();
    gang_of_four::bihavioral::mediator::demo();
    gang_of_four::bihavioral::memento::demo();
    gang_of_four::bihavioral::observer::demo();
    gang_of_four::bihavioral::state::demo();
    gang_of_four::bihavioral::strategy::demo();
    gang_of_four::bihavioral::template_method::demo();
    gang_of_four::bihavioral::typestate::demo();
    gang_of_four::bihavioral::visitor::demo();

    println!("=== Stability ===");
    stability::retry::demo();
    stability::failover::demo();
    stability::fallback::demo();
    stability::circuit_breaker::demo();
    stability::rate_limit::demo();
    stability::throttling::demo();
    stability::backoff::demo();
    stability::timeout::demo();
    stability::debounce::demo();
    stability::backpressure::demo();
    stability::graceful_degradation::demo();
}
