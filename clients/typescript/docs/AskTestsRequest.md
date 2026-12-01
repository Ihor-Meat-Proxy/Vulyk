
# AskTestsRequest


## Properties

Name | Type
------------ | -------------
`case_ids` | Array&lt;string&gt;
`config_id` | string
`question` | string

## Example

```typescript
import type { AskTestsRequest } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "case_ids": null,
  "config_id": null,
  "question": null,
} satisfies AskTestsRequest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as AskTestsRequest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


