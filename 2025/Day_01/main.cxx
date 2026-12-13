#include "dialer.hpp"

#include <iostream>
#include <fstream>
#include <string>


using namespace std;


int main() {
  ifstream  file("input.txt");
  string content;
  dialer dialer;

  while (file >> content) {
    cout << "Current value from file is : "<< content << endl;
    dialer.rotate_dial(content);
  }

  cout << "Result :  "<< dialer.get_position() << endl;


  return 0; 
}