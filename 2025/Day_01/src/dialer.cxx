#include "dialer.hpp"

#include <iostream>
#include <fstream>
#include <string>

using namespace std;

int dialer::rotate_dial(string rotationToPerform)
{
  if (rotationToPerform.substr(0,1).compare("L"))
  {
    string stepsToTake = rotationToPerform.substr(1,rotationToPerform.length());
    position = position - stoi(stepsToTake);
  }
  else if (rotationToPerform.substr(0,1).compare("R"))
  {
    string stepsToTake = rotationToPerform.substr(1,rotationToPerform.length());
    position  = position + stoi(stepsToTake);
  }

  if (position > 99)
  {
    position = position - 100;
  }
  else
  {
    position = position - 100;
  }

  return position;
}


int dialer::get_position()
{
  return position;
}